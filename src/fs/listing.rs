use std::path::PathBuf;
use crate::fs::FileEntry;

pub async fn list_dir(path: PathBuf, show_hidden: bool) -> Result<Vec<FileEntry>, std::io::Error> {
    tokio::task::spawn_blocking(move || {
        let mut entries = Vec::new();
        for entry in std::fs::read_dir(&path)? {
            let entry = entry?;
            let name = entry.file_name().to_string_lossy().into_owned();
            if !show_hidden && name.starts_with('.') {
                continue;
            }
            let file_type = entry.file_type()?;
            let is_symlink = file_type.is_symlink();
            let real_meta = entry.path().metadata().ok();
            let is_broken_symlink = is_symlink && real_meta.is_none();
            let is_dir = real_meta
                .as_ref()
                .map(|m| m.is_dir())
                .unwrap_or(false);
            let size = real_meta
                .as_ref()
                .map(|m| m.len())
                .unwrap_or(0);
            let modified = real_meta
                .as_ref()
                .and_then(|m| m.modified().ok());

            entries.push(FileEntry {
                name,
                path: entry.path(),
                is_dir,
                size,
                modified,
                is_symlink,
                is_broken_symlink,
            });
        }

        // Sort: dirs first, then files, alphabetically (case-insensitive) within each group
        entries.sort_by(|a, b| {
            b.is_dir.cmp(&a.is_dir)
                .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
        });

        Ok(entries)
    })
    .await
    .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?
}
