//! Native desktop conventions, kept independent of UI and process-global test state.
use std::{ffi::OsString, path::PathBuf};

#[derive(Clone, Copy)]
pub enum Desktop {
    Linux,
    Windows,
    Mac,
}

// Never move an existing library or create an empty one over it during an upgrade.
fn linux_library(base: PathBuf) -> PathBuf {
    let current = base.join("stillotter");
    let legacy = base.join("stillroom");
    if !current.exists() && legacy.is_dir() {
        legacy
    } else {
        current
    }
}

pub fn library_path_for(
    platform: Desktop,
    env: impl Fn(&str) -> Option<OsString>,
) -> Result<PathBuf, String> {
    let value = |key| env(key).filter(|v| !v.is_empty()).map(PathBuf::from);
    if let Some(root) = value("STILLOTTER_DATA_DIR").or_else(|| value("STILLROOM_DATA_DIR")) {
        return Ok(root);
    }
    let root = match platform {
        Desktop::Linux => value("XDG_DATA_HOME")
            .or_else(|| value("HOME").map(|p| p.join(".local/share")))
            .map(linux_library),
        Desktop::Windows => value("LOCALAPPDATA")
            .or_else(|| value("USERPROFILE").map(|p| p.join("AppData/Local")))
            .map(|p| p.join("StillOtter")),
        Desktop::Mac => value("HOME").map(|p| p.join("Library/Application Support/StillOtter")),
    };
    root.ok_or_else(|| {
        "Cannot locate your local library. Set STILLOTTER_DATA_DIR to a writable folder.".into()
    })
}

pub fn library_path() -> Result<PathBuf, String> {
    let desktop = if cfg!(target_os = "windows") {
        Desktop::Windows
    } else if cfg!(target_os = "macos") {
        Desktop::Mac
    } else {
        Desktop::Linux
    };
    library_path_for(desktop, |key| std::env::var_os(key))
}

pub fn shortcut(key: &str) -> String {
    format!(
        "{}+{key}",
        if cfg!(target_os = "macos") {
            "Cmd"
        } else {
            "Ctrl"
        }
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    fn path(platform: Desktop, vars: &[(&str, &str)]) -> Result<PathBuf, String> {
        library_path_for(platform, |key| {
            vars.iter()
                .find(|(k, _)| *k == key)
                .map(|(_, v)| OsString::from(v))
        })
    }
    #[test]
    fn linux_library_uses_existing_boards_and_respects_explicit_overrides() {
        let base = std::env::temp_dir().join(format!("stillotter-path-{}", crate::domain::id()));
        let legacy = base.join("stillroom");
        let current = base.join("stillotter");
        assert_eq!(linux_library(base.clone()), current);
        std::fs::create_dir_all(&legacy).unwrap();
        assert_eq!(linux_library(base.clone()), legacy);
        std::fs::create_dir(&current).unwrap();
        assert_eq!(linux_library(base.clone()), current);
        std::fs::remove_dir(legacy).unwrap();
        std::fs::remove_dir(current).unwrap();
        std::fs::remove_dir(base).unwrap();
        let old = ("STILLROOM_DATA_DIR", "/old");
        assert_eq!(path(Desktop::Linux, &[old]).unwrap(), PathBuf::from("/old"));
        assert_eq!(
            path(Desktop::Linux, &[old, ("STILLOTTER_DATA_DIR", "/new")]).unwrap(),
            PathBuf::from("/new")
        );
    }
    #[test]
    fn native_paths_use_each_platform_convention() {
        assert_eq!(
            path(Desktop::Linux, &[("HOME", "/home/artist")]).unwrap(),
            PathBuf::from("/home/artist/.local/share/stillotter")
        );
        assert_eq!(
            path(Desktop::Linux, &[("XDG_DATA_HOME", "/data")]).unwrap(),
            PathBuf::from("/data/stillotter")
        );
        assert_eq!(
            path(Desktop::Mac, &[("HOME", "/Users/Artist Name")]).unwrap(),
            PathBuf::from("/Users/Artist Name/Library/Application Support/StillOtter")
        );
        assert_eq!(
            path(
                Desktop::Windows,
                &[("LOCALAPPDATA", "C:/Users/Artist/AppData/Local")]
            )
            .unwrap(),
            PathBuf::from("C:/Users/Artist/AppData/Local").join("StillOtter")
        );
        assert_eq!(
            path(Desktop::Windows, &[("USERPROFILE", "C:/Users/Artist")]).unwrap(),
            PathBuf::from("C:/Users/Artist").join("AppData/Local/StillOtter")
        );
    }
    #[test]
    fn explicit_override_works_everywhere_and_missing_home_is_an_error() {
        for desktop in [Desktop::Linux, Desktop::Windows, Desktop::Mac] {
            assert_eq!(
                path(desktop, &[("STILLOTTER_DATA_DIR", "/disposable/日本語")]).unwrap(),
                PathBuf::from("/disposable/日本語")
            );
            assert!(path(desktop, &[]).is_err());
            assert!(path(desktop, &[("HOME", ""), ("LOCALAPPDATA", "")]).is_err());
        }
    }
}
