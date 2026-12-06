//! Native desktop conventions, kept independent of UI and process-global test state.
use std::{ffi::OsString, path::PathBuf};

#[derive(Clone, Copy)]
pub enum Desktop {
    Linux,
    Windows,
    Mac,
}

pub fn library_path_for(
    platform: Desktop,
    env: impl Fn(&str) -> Option<OsString>,
) -> Result<PathBuf, String> {
    let value = |key| env(key).filter(|v| !v.is_empty()).map(PathBuf::from);
    if let Some(root) = value("STILLROOM_DATA_DIR") {
        return Ok(root);
    }
    let root = match platform {
        Desktop::Linux => value("XDG_DATA_HOME")
            .or_else(|| value("HOME").map(|p| p.join(".local/share")))
            .map(|p| p.join("stillroom")),
        Desktop::Windows => value("LOCALAPPDATA")
            .or_else(|| value("USERPROFILE").map(|p| p.join("AppData/Local")))
            .map(|p| p.join("StillOtter")),
        Desktop::Mac => value("HOME").map(|p| p.join("Library/Application Support/StillOtter")),
    };
    root.ok_or_else(|| {
        "Cannot locate your local library. Set STILLROOM_DATA_DIR to a writable folder.".into()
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
    fn native_paths_preserve_linux_and_use_each_platform_convention() {
        assert_eq!(
            path(Desktop::Linux, &[("HOME", "/home/artist")]).unwrap(),
            PathBuf::from("/home/artist/.local/share/stillroom")
        );
        assert_eq!(
            path(Desktop::Linux, &[("XDG_DATA_HOME", "/data")]).unwrap(),
            PathBuf::from("/data/stillroom")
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
                path(desktop, &[("STILLROOM_DATA_DIR", "/disposable/日本語")]).unwrap(),
                PathBuf::from("/disposable/日本語")
            );
            assert!(path(desktop, &[]).is_err());
            assert!(path(desktop, &[("HOME", ""), ("LOCALAPPDATA", "")]).is_err());
        }
    }
}
