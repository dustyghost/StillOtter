//! Native file choosers, run by the dialog worker. No shell interpolation.
use std::path::PathBuf;
#[cfg(target_os = "linux")]
use std::process::Command;
#[derive(Clone, Copy)]
pub enum Kind {
    Images,
    Import,
    Export,
}
#[cfg(target_os = "linux")]
pub fn choose(kind: Kind) -> Result<Vec<PathBuf>, String> {
    let mut cmd = Command::new("zenity");
    cmd.arg("--file-selection");
    match kind {
        Kind::Images => {
            cmd.args([
                "--title=Add image references",
                "--multiple",
                "--separator=\u{1f}",
                "--file-filter=Raster images | *.png *.jpg *.jpeg *.webp *.gif *.bmp",
                "--file-filter=All files | *",
            ]);
        }
        Kind::Import => {
            cmd.args([
                "--title=Import board as a copy",
                "--file-filter=StillOtter boards | *.moodboard",
            ]);
        }
        Kind::Export => {
            cmd.args([
                "--title=Save portable board — choose a new filename",
                "--save",
                "--filename=Board.moodboard",
            ]);
        }
    }
    let output=cmd.output().map_err(|e|format!("Cannot open file chooser: {e}. Install zenity; images and boards can also be dropped into the window."))?;
    if output.status.code() == Some(1) {
        return Ok(vec![]);
    }
    if !output.status.success() {
        return Err(format!(
            "File chooser failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    let s =
        String::from_utf8(output.stdout).map_err(|_| "File chooser returned a non-UTF-8 path")?;
    Ok(s.trim_end_matches('\n')
        .split('\u{1f}')
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .collect())
}

// rfd dispatches macOS dialogs to the running native application event loop.
// The synchronous call stays on our worker, so arranging the canvas remains responsive.
#[cfg(any(target_os = "windows", target_os = "macos"))]
pub fn choose(kind: Kind) -> Result<Vec<PathBuf>, String> {
    let dialog = rfd::FileDialog::new();
    Ok(match kind {
        Kind::Images => dialog
            .set_title("Add image references")
            .add_filter(
                "Raster images",
                &["png", "jpg", "jpeg", "webp", "gif", "bmp"],
            )
            .pick_files()
            .unwrap_or_default(),
        Kind::Import => dialog
            .set_title("Import board as a copy")
            .add_filter("StillOtter boards", &["moodboard"])
            .pick_file()
            .into_iter()
            .collect(),
        Kind::Export => dialog
            .set_title("Save portable board — choose a new filename")
            .add_filter("StillOtter boards", &["moodboard"])
            .set_file_name("Board.moodboard")
            .save_file()
            .into_iter()
            .collect(),
    })
}
