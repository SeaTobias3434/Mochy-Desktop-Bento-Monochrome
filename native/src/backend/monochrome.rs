use mochy_core::modules::{matches_recording, Found, Track};
use reqwest::{Client, StatusCode, Url};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tokio::sync::Mutex;

const BASE: &str = "https://conductor.monochrome.st/";
const BACKOFF: [u64; 3] = [60, 300, 900];

#[derive(Default)]
struct State {
    session: Option<String>,
    expires: u64,
    failures: usize,
    retry: Option<Instant>,
    limited_until: Option<Instant>,
}

pub(super) struct Provider {
    profile: PathBuf,
    state: std::sync::Arc<Mutex<State>>,
    http: Client,
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

fn check(profile: &Path, renew: bool) -> Option<Value> {
    if let Some(exe) = std::env::current_exe().ok().and_then(|p| {
        p.parent()
            .map(|d| d.join("components/monochrome/Monochrome.exe"))
    }) {
        if exe.is_file() {
            return run_check(exe.parent()?, profile, renew);
        }
    }
    let dir = std::env::temp_dir().join(format!("MochyCheck-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir(&dir).ok()?;
    let result = (|| {
        macro_rules! extract {
            ($name:literal) => {
                std::fs::write(
                    dir.join($name),
                    include_bytes!(concat!(env!("OUT_DIR"), "/", $name)),
                )
                .ok()?
            };
        }
        extract!("Monochrome.exe");
        extract!("Microsoft.Web.WebView2.Core.dll");
        extract!("Microsoft.Web.WebView2.WinForms.dll");
        extract!("WebView2Loader.dll");
        run_check(&dir, profile, renew)
    })();
    let _ = std::fs::remove_dir_all(dir);
    result
}

fn run_check(dir: &Path, profile: &Path, renew: bool) -> Option<Value> {
    let output = std::process::Command::new(dir.join("Monochrome.exe"))
        .current_dir(dir)
        .arg(profile)
        .arg(if renew { "renew" } else { "check" })
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    serde_json::from_slice(&output.stdout).ok()
}

fn validated(value: Value, at: u64) -> Option<(String, u64)> {
    let token = value["session"].as_str()?;
    if token.len() > 8192 || token.trim().is_empty() || token.chars().any(char::is_control) {
        return None;
    }
    let mut expiry = value["expires"].as_u64()?;
    if expiry > 100_000_000_000 {
        expiry /= 1000;
    }
    (expiry > at + 30 && expiry <= 100_000_000_000).then(|| (token.trim().to_owned(), expiry))
}

impl Provider {
    pub(super) fn new(profile: PathBuf) -> Self {
        Self {
            profile,
            state: Default::default(),
            http: Client::builder()
                .redirect(reqwest::redirect::Policy::none())
                .timeout(Duration::from_secs(8))
                .build()
                .expect("Monochrome HTTP client"),
        }
    }

    async fn session(&self, rejected: Option<&str>, manual: bool) -> Option<String> {
        self.session_with(rejected, manual, check).await
    }

    async fn session_with(
        &self,
        rejected: Option<&str>,
        manual: bool,
        fetch: impl FnOnce(&Path, bool) -> Option<Value> + Send + 'static,
    ) -> Option<String> {
        // Hold the lock through the interactive check so concurrent tracks share it.
        let mut state = self.state.clone().lock_owned().await;
        if state
            .limited_until
            .is_some_and(|until| until > Instant::now())
        {
            return None;
        }
        let renew = rejected.is_some() && rejected == state.session.as_deref();
        if renew {
            state.session = None;
            state.expires = 0;
            state.retry = None;
        } else if state.expires > now() + 1800 {
            if let Some(session) = &state.session {
                return Some(session.clone());
            }
        }
        let expired = state.session.is_some() && state.expires <= now() + 30;
        if expired {
            state.session = None;
        } else if !manual && state.retry.is_some_and(|until| until > Instant::now()) {
            return state.session.clone();
        }
        let profile = self.profile.clone();
        // A playback timeout must not release the single-flight lock while WebView2 is open.
        tokio::task::spawn_blocking(move || {
            let response = fetch(&profile, renew).and_then(|v| validated(v, now()));
            if let Some((token, expires)) = response {
                state.expires = expires;
                state.session = Some(token);
                state.failures = 0;
                state.retry = (state.expires <= now() + 1800)
                    .then(|| Instant::now() + Duration::from_secs(60));
            } else {
                let wait = BACKOFF[state.failures.min(BACKOFF.len() - 1)];
                state.failures += 1;
                state.retry = Some(Instant::now() + Duration::from_secs(wait));
            }
            state.session.clone().filter(|_| state.expires > now() + 30)
        })
        .await
        .ok()
        .flatten()
    }

    pub(super) async fn connect(&self) -> bool {
        self.session(None, true).await.is_some()
    }

    pub(super) async fn resolve(&self, track: &Track) -> Option<Found> {
        // Catalog lookup needs no session. Overlap it with cold WebView startup.
        if self
            .state
            .lock()
            .await
            .limited_until
            .is_some_and(|until| until > Instant::now())
        {
            return None;
        }
        let query = format!("{} {}", track.artist, track.title);
        let lookup = self
            .http
            .get(format!("{BASE}catalog/search/tracks"))
            .query(&[("q", query.as_str()), ("limit", "10")])
            .send();
        let (session, response) = tokio::join!(self.session(None, false), lookup);
        let mut session = session?;
        let catalog: Value = response.ok()?.error_for_status().ok()?.json().await.ok()?;
        let id = catalog["tracks"]
            .as_array()?
            .iter()
            .find_map(|t| recording_id(track, t))?;
        let mut url = Url::parse(BASE).ok()?;
        url.path_segments_mut().ok()?.extend(["v2", "play", id]);
        for attempt in 0..2 {
            let mut request = self.http.get(url.clone()).query(&[("q", "lossless")]);
            if !session.is_empty() {
                request = request.query(&[("s", &session)]);
            }
            let response = request.send().await.ok()?;
            if response.status() == StatusCode::UNAUTHORIZED && attempt == 0 {
                session = self.session(Some(&session), false).await?;
                continue;
            }
            if response.status() == StatusCode::TOO_MANY_REQUESTS {
                let wait = response
                    .headers()
                    .get("retry-after")
                    .and_then(|h| h.to_str().ok()?.parse::<u64>().ok())
                    .unwrap_or(60);
                self.state.lock().await.limited_until =
                    Some(Instant::now() + Duration::from_secs(wait.min(86400)));
                return None;
            }
            let data: Value = response.error_for_status().ok()?.json().await.ok()?;
            let audio = Url::parse(BASE).ok()?.join(data["url"].as_str()?).ok()?;
            if audio.scheme() != "https"
                || !audio.username().is_empty()
                || audio.password().is_some()
            {
                return None;
            }
            return Some(Found {
                url: audio.into(),
                module: "Monochrome".into(),
                format: "FLAC".into(),
            });
        }
        None
    }
}

fn recording_id<'a>(track: &Track, t: &'a Value) -> Option<&'a str> {
    if t["playable"] == false {
        return None;
    }
    let duration = t["duration"].as_f64()?;
    let seconds = if duration > 10000.0 {
        duration / 1000.0
    } else {
        duration
    };
    let artists = t["artistNames"]
        .as_array()
        .or_else(|| t["artists"].as_array())?;
    let matches = artists.iter().any(|a| {
        let artist = a
            .as_str()
            .or_else(|| a["displayName"].as_str())
            .or_else(|| a["name"].as_str());
        matches_recording(
            track,
            &json!({"title":t["title"],"artist":artist,"duration":seconds}),
        )
    });
    if !matches {
        return None;
    }
    t["trackId"].as_str().or_else(|| t["id"].as_str())
}

#[cfg(test)]
mod renewal_tests {
    use super::*;

    #[test]
    fn rejects_bad_sessions_and_normalizes_epoch() {
        let t = 1_800_000_000;
        for s in ["", " ", "bad\nvalue"] {
            assert!(validated(json!({"session":s,"expires":t+500}), t).is_none());
        }
        for expiry in [t - 1, t, t + 30] {
            assert!(validated(json!({"session":"test","expires":expiry}), t).is_none());
        }
        assert_eq!(
            validated(json!({"session":"test","expires":(t+600)*1000}), t)
                .unwrap()
                .1,
            t + 600
        );
    }

    #[tokio::test]
    async fn unauthorized_renews_once_despite_retry_deadline() {
        let p = Provider::new(PathBuf::new());
        p.session_with(None, false, |_, _| {
            Some(json!({"session":"first","expires":now()+120}))
        })
        .await
        .unwrap();
        let call = || {
            p.session_with(Some("first"), false, |_, force| {
                assert!(force);
                Some(json!({"session":"second","expires":now()+5000}))
            })
        };
        let (a, b) = tokio::join!(call(), call());
        assert_eq!(a.as_deref(), Some("second"));
        assert_eq!(a, b);
    }

    #[tokio::test]
    async fn expiry_overrides_backoff_and_failed_renewal_never_reuses_rejected_session() {
        let p = Provider::new(PathBuf::new());
        {
            let mut s = p.state.lock().await;
            s.session = Some("old".into());
            s.expires = now() - 1;
            s.retry = Some(Instant::now() + Duration::from_secs(120));
        }
        let result = p
            .session_with(None, false, |_, _| {
                Some(json!({"session":"new","expires":now()+5000}))
            })
            .await;
        assert_eq!(result.as_deref(), Some("new"));
        assert!(p
            .session_with(Some("new"), false, |_, _| None)
            .await
            .is_none());
        assert!(p
            .session_with(None, false, |_, _| panic!("retry too soon"))
            .await
            .is_none());
        assert_eq!(p.state.lock().await.failures, 1);
    }
}
