use mochy_core::{library::Library, link::LinkHub, local::LocalMusic};
use tokio::time::{sleep, Duration};
#[tokio::main]
async fn main() -> Result<(), String> {
    let dir = std::env::temp_dir().join("MochyQA-Link-Bento28");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let library = Library::open(dir.join("Library.json"));
    let hub = LinkHub::new(library.clone(), LocalMusic::new(&dir));
    hub.start("1.0.9", |_, _| {}).await;
    let mut devices = hub.state().await.devices;
    if devices.is_empty() && std::env::args().any(|a| a == "--receive") {
        let view = hub.open_pairing().await?;
        println!("{} {}", view.code, view.port);
        for _ in 0..90 {
            sleep(Duration::from_secs(1)).await;
            devices = hub.state().await.devices;
            if !devices.is_empty() {
                break;
            }
        }
        hub.close_pairing().await;
        if devices.is_empty() {
            return Err("Pairing timeout".into());
        }
    } else if devices.is_empty() {
        let mut line = String::new();
        std::io::stdin().read_line(&mut line).unwrap();
        let (host, code) = line
            .trim()
            .split_once(' ')
            .ok_or("Missing pairing details")?;
        let mut peer = None;
        for _ in 0..12 {
            sleep(Duration::from_millis(400)).await;
            peer = hub
                .state()
                .await
                .nearby
                .into_iter()
                .find(|p| p.host == host);
            if peer.is_some() {
                break;
            }
        }
        println!("mDNS: {}", peer.is_some());
        let device = hub
            .pair(peer.map(|p| p.id), Some(host.into()), code.into())
            .await?;
        devices.push(device);
        println!("paired");
    } else {
        println!("reloaded pairing");
    }
    assert_eq!(devices.len(), 1);
    let id = &devices[0].id;
    let cleanup = std::env::args().any(|a| a == "--unlink");
    for _ in 0..45 {
        sleep(Duration::from_secs(1)).await;
        if let Some(d) = hub.state().await.devices.first() {
            if d.live && cleanup {
                hub.unlink(id).await;
                println!("temporary pairing removed");
                return Ok(());
            }
            if d.live && d.last_sync_at > 0 {
                println!("live, sync timestamp verified, mirror={:?}, phone allows mirror={:?}, likes={}, shared files={}",d.mirror_library,d.they_mirror,library.all_liked().await.len(),d.file_count);
                if !cleanup {
                    let report = match hub.sync(id).await {
                        Err(e) if e == "Already syncing" => continue,
                        result => result?,
                    };
                    println!("repeat sync: {report}");
                    return Ok(());
                }
            }
        }
    }
    Err("Timed out waiting for sync".into())
}
