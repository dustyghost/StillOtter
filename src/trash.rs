//! Reversible local-library deletion. Portable exports and source images are never touched.
use crate::{
    domain::*,
    persistence::{self, Entry},
};
use std::{
    fs,
    path::{Path, PathBuf},
};
#[derive(Clone)]
pub struct Receipt {
    pub entry: Entry,
    pub trashed: PathBuf,
}
fn sync(dir: &Path) {
    if let Ok(f) = fs::File::open(dir) {
        let _ = f.sync_all();
    }
}
pub fn move_to_trash(root: &Path, entry: &Entry) -> Result<Receipt, String> {
    if !safe_id(&entry.id)
        || entry.path.parent() != Some(root)
        || entry.path.extension().is_none_or(|s| s != "moodboard")
    {
        return Err("Board is outside the local library".into());
    }
    let board = persistence::read_board(&entry.path)?;
    if board.id != entry.id {
        return Err("Board identity changed; reopen the library before deleting".into());
    }
    let dir = root.join(".trash");
    if fs::symlink_metadata(&dir).is_ok_and(|m| m.file_type().is_symlink()) {
        return Err("The library trash must be a real directory".into());
    }
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let trashed = dir.join(format!("{}--{}.moodboard", board.id, id()));
    fs::rename(&entry.path, &trashed).map_err(|e| e.to_string())?;
    sync(root);
    sync(&dir);
    let mut entry = entry.clone();
    entry.name = board.name;
    entry.count = board.images.len();
    entry.updated = board.updated;
    // Keep the disposable thumbnail cache for Undo; the board file carries every original image.
    Ok(Receipt { entry, trashed })
}
pub fn restore(receipt: &Receipt) -> Result<Entry, String> {
    let board = persistence::read_board(&receipt.trashed)?;
    if board.id != receipt.entry.id {
        return Err("Trashed board identity changed".into());
    }
    fs::hard_link(&receipt.trashed, &receipt.entry.path)
        .map_err(|e| format!("Cannot restore without overwriting an existing file: {e}"))?;
    // If cleanup fails, keeping an extra trash copy is safer than reporting a failed restore.
    let _ = fs::remove_file(&receipt.trashed);
    if let Some(parent) = receipt.entry.path.parent() {
        sync(parent);
    }
    if let Some(parent) = receipt.trashed.parent() {
        sync(parent);
    }
    Ok(receipt.entry.clone())
}
