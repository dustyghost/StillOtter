//! Native Linux file chooser, run outside the UI thread. No shell interpolation.
use std::{path::PathBuf, process::Command};
#[derive(Clone, Copy)]
pub enum Kind {
    Images,
    Import,
    Export,
}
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
    if !output.status.success() {
        return Ok(vec![]);
    }
    let s =
        String::from_utf8(output.stdout).map_err(|_| "File chooser returned a non-UTF-8 path")?;
    Ok(s.trim_end_matches('\n')
        .split('\u{1f}')
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .collect())
}
