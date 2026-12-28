//! Pure removal planning for the future Rust host. No filesystem calls, no process launching.
//! Only feed records from a trusted installation registry and verified package manifest.
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Scope { Install, Shortcut, AppData }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind { Executable, PackageFile, Shortcut, Preference, LibraryMetadata, CacheNonMedia, UserMedia, Unknown }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub scope: Scope,
    pub kind: Kind,
    pub relative_file: String,
    pub owned: bool,
    pub is_regular_file: bool,
    pub contains_user_media: bool,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanError { UnconfirmedPurge, InvalidPath, Duplicate }
#[derive(Debug, Default)]
pub struct Plan { pub selected: Vec<Entry>, pub preserved: Vec<Entry> }

fn expected_scope(kind: Kind) -> Option<Scope> {
    match kind {
        Kind::Executable | Kind::PackageFile => Some(Scope::Install),
        Kind::Shortcut => Some(Scope::Shortcut),
        Kind::Preference | Kind::LibraryMetadata | Kind::CacheNonMedia => Some(Scope::AppData),
        Kind::UserMedia | Kind::Unknown => None,
    }
}

pub fn valid_relative_file(path: &str) -> bool {
    if path.is_empty() || path.len() > 1024 || path.starts_with('/') || path.contains('\\') || path.contains(':') {
        return false;
    }
    path.split('/').all(|part| {
        if part.is_empty() || part == "." || part == ".." ||
           part.starts_with(' ') || part.starts_with('.') || part.ends_with(' ') || part.ends_with('.') ||
           part.chars().any(|c| c.is_control() || "<>\"|?*".contains(c)) {
            return false;
        }
        let stem = part.split('.').next().unwrap_or("").to_ascii_uppercase();
        let device = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
            || ["COM", "LPT"].iter().any(|prefix| {
                stem.strip_prefix(*prefix).map(|tail| matches!(tail, "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³")).unwrap_or(false)
            });
        !device
    })
}

pub fn plan_removal(entries: &[Entry], purge: bool, confirmed: bool) -> Result<Plan, PlanError> {
    if purge && !confirmed { return Err(PlanError::UnconfirmedPurge); }
    let mut plan = Plan::default();
    let mut seen = HashSet::new();
    for e in entries {
        if !e.owned || !e.is_regular_file || e.contains_user_media ||
           expected_scope(e.kind) != Some(e.scope) || (e.scope == Scope::AppData && !purge) {
            plan.preserved.push(e.clone());
            continue;
        }
        if !valid_relative_file(&e.relative_file) { return Err(PlanError::InvalidPath); }
        if !seen.insert((e.scope, e.relative_file.to_lowercase())) { return Err(PlanError::Duplicate); }
        plan.selected.push(e.clone());
    }
    Ok(plan)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn e(scope: Scope, kind: Kind, file: &str) -> Entry {
        Entry { scope, kind, relative_file: file.into(), owned: true, is_regular_file: true, contains_user_media: false }
    }
    #[test] fn preserve_default_and_music() {
        let es = vec![e(Scope::Install, Kind::Executable, "mochy.exe"), e(Scope::AppData, Kind::Preference, "prefs.json"), e(Scope::AppData, Kind::UserMedia, "song.mp3")];
        let keep = plan_removal(&es, false, false).unwrap();
        assert_eq!(keep.selected.len(), 1);
        assert_eq!(keep.preserved.len(), 2);
        let purge = plan_removal(&es, true, true).unwrap();
        assert_eq!(purge.selected.len(), 2);
        assert_eq!(purge.preserved[0].kind, Kind::UserMedia);
    }
    #[test] fn no_unconfirmed_purge() { assert!(matches!(plan_removal(&[], true, false), Err(PlanError::UnconfirmedPurge))); }
    #[test] fn reject_unsafe_paths() {
        for p in ["../foo", "/tmp/file", "C:/foo", "a\\b", "foo:stream", "a//b", "a/CON.txt", "a.", "a/"] { assert!(!valid_relative_file(p), "{p}"); }
        assert!(valid_relative_file("resources/icon.png"));
    }
    #[test] fn protect_marked_media_and_directories() {
        let mut x = e(Scope::AppData, Kind::CacheNonMedia, "download.mp3"); x.contains_user_media = true;
        let mut y = e(Scope::Install, Kind::PackageFile, "folder"); y.is_regular_file = false;
        assert!(plan_removal(&[x,y], true, true).unwrap().selected.is_empty());
    }
    #[test] fn reject_duplicate_entries() {
        let a=e(Scope::Install, Kind::PackageFile, "lib/file.dll"); let b=e(Scope::Install, Kind::PackageFile, "lib/FILE.DLL");
        assert!(matches!(plan_removal(&[a,b],false,false), Err(PlanError::Duplicate)));
    }
}
