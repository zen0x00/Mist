use std::path::PathBuf;
use std::time::SystemTime;

pub mod listing;
pub mod watcher;
pub mod ops;
pub mod search;
pub mod archives;

#[derive(Clone, Debug)]
pub struct FileEntry {
    pub name: String,
    pub path: PathBuf,
    pub is_dir: bool,
    pub size: u64,
    pub modified: Option<SystemTime>,
    pub is_symlink: bool,
    pub is_broken_symlink: bool,
}

impl FileEntry {
    pub fn display_size(&self) -> String {
        if self.is_dir {
            return String::new();
        }
        match self.size {
            s if s < 1024 => format!("{} B", s),
            s if s < 1024 * 1024 => format!("{:.1} KB", s as f64 / 1024.0),
            s if s < 1024 * 1024 * 1024 => format!("{:.1} MB", s as f64 / (1024.0 * 1024.0)),
            s => format!("{:.1} GB", s as f64 / (1024.0 * 1024.0 * 1024.0)),
        }
    }
}
