use std::path::PathBuf;
use crate::fs::FileEntry;

pub async fn search(root: PathBuf, query: String) -> Vec<FileEntry> {
    tokio::task::spawn_blocking(move || {
        let query_lower = query.to_lowercase();
        let mut results = Vec::new();
        search_recursive(&root, &query_lower, &mut results);
        results
    })
    .await
    .unwrap_or_default()
}

fn search_recursive(dir: &PathBuf, query: &str, results: &mut Vec<FileEntry>) {
    let read_dir = match std::fs::read_dir(dir) {
        Ok(rd) => rd,
        Err(_) => return,
    };

    for entry in read_dir.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = entry.path();

        if name.to_lowercase().contains(query) {
            let meta = path.metadata().ok();
            let is_dir = meta.as_ref().map(|m| m.is_dir()).unwrap_or(false);
            results.push(FileEntry {
                name: name.clone(),
                path: path.clone(),
                is_dir,
                size: meta.as_ref().map(|m| m.len()).unwrap_or(0),
                modified: meta.as_ref().and_then(|m| m.modified().ok()),
                is_symlink: false,
                is_broken_symlink: false,
            });
        }

        if path.is_dir() && !name.starts_with('.') {
            search_recursive(&path, query, results);
        }
    }
}
