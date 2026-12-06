//! Local library and portable files. Atomic, synced writes; exports never overwrite.
use crate::{domain::*, imaging};
use std::{
    fs::{self, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
};
pub const MAX_FILE_BYTES: u64 = 256 * 1024 * 1024;
pub fn library_path() -> PathBuf {
    std::env::var_os("STILLROOM_DATA_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            std::env::var_os("XDG_DATA_HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| {
                    PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".local/share")
                })
                .join("stillroom")
        })
}
pub fn read_board(path: &Path) -> Result<Board, String> {
    let f = fs::File::open(path).map_err(|e| e.to_string())?;
    if f.metadata().map_err(|e| e.to_string())?.len() > MAX_FILE_BYTES {
        return Err("Board exceeds 256 MB".into());
    }
    let mut bytes = vec![];
    f.take(MAX_FILE_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() as u64 > MAX_FILE_BYTES {
        return Err("Board exceeds 256 MB".into());
    }
    let board: Board =
        serde_json::from_slice(&bytes).map_err(|e| format!("Invalid board file: {e}"))?;
    board.validate()?;
    for i in &board.images {
        imaging::decode(&i.data)?;
    }
    Ok(board)
}
pub fn write_board(path: &Path, board: &Board, overwrite: bool) -> Result<(), String> {
    board.validate()?;
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    let tmp = parent.join(format!(".stillroom-{}.tmp", id()));
    let result = (|| {
        let mut f = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&tmp)
            .map_err(|e| e.to_string())?;
        serde_json::to_writer(&mut f, board).map_err(|e| e.to_string())?;
        f.flush().map_err(|e| e.to_string())?;
        if f.metadata().map_err(|e| e.to_string())?.len() > MAX_FILE_BYTES {
            return Err("Portable file exceeds 256 MB; reduce board size".into());
        }
        f.sync_all().map_err(|e| e.to_string())?;
        drop(f);
        if overwrite {
            fs::rename(&tmp, path).map_err(|e| e.to_string())?
        } else {
            fs::hard_link(&tmp, path).map_err(|e| {
                format!("Could not create file (existing files are never overwritten): {e}")
            })?;
            fs::remove_file(&tmp).map_err(|e| e.to_string())?;
        }
        if let Ok(dir) = fs::File::open(parent) {
            let _ = dir.sync_all();
        }
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result
}
#[derive(Clone)]
pub struct Entry {
    pub id: String,
    pub name: String,
    pub count: usize,
    pub updated: u64,
    pub path: PathBuf,
    pub preview: PathBuf,
}
pub struct Library {
    pub root: PathBuf,
    pub entries: Vec<Entry>,
    pub warnings: Vec<String>,
}
impl Library {
    pub fn open(root: PathBuf) -> Result<Self, String> {
        fs::create_dir_all(&root).map_err(|e| e.to_string())?;
        let mut s = Self {
            root,
            entries: vec![],
            warnings: vec![],
        };
        s.refresh()?;
        Ok(s)
    }
    pub fn refresh(&mut self) -> Result<(), String> {
        self.entries.clear();
        self.warnings.clear();
        for entry in fs::read_dir(&self.root).map_err(|e| e.to_string())? {
            let path = entry.map_err(|e| e.to_string())?.path();
            if path.extension().is_none_or(|s| s != "moodboard") {
                continue;
            }
            match read_board(&path) {
                Ok(b) => self.entries.push(Entry {
                    id: b.id.clone(),
                    name: b.name,
                    count: b.images.len(),
                    updated: b.updated,
                    path,
                    preview: self.root.join(format!("{}.png", b.id)),
                }),
                Err(e) => self.warnings.push(format!("{}: {e}", path.display())),
            }
        }
        self.entries.sort_by_key(|e| std::cmp::Reverse(e.updated));
        Ok(())
    }
    pub fn save(&mut self, b: &Board) -> Result<(), String> {
        if !safe_id(&b.id) {
            return Err("Invalid board ID".into());
        }
        write_board(&self.root.join(format!("{}.moodboard", b.id)), b, true)?;
        let preview = imaging::preview(b);
        if let Err(e) = preview.save(self.root.join(format!("{}.png", b.id))) {
            self.warnings
                .push(format!("Board saved, preview unavailable: {e}"))
        }
        let path = self.root.join(format!("{}.moodboard", b.id));
        self.entries.retain(|e| e.id != b.id);
        self.entries.insert(
            0,
            Entry {
                id: b.id.clone(),
                name: b.name.clone(),
                count: b.images.len(),
                updated: b.updated,
                path,
                preview: self.root.join(format!("{}.png", b.id)),
            },
        );
        Ok(())
    }
}
