use std::io::Write;
use std::path::PathBuf;

#[derive(Clone, Debug)]
pub struct Bookmark {
    pub path: PathBuf,
    pub label: Option<String>,
}

pub fn parse_bookmarks(content: &str) -> Vec<Bookmark> {
    content
        .lines()
        .filter(|l| !l.trim().is_empty())
        .filter_map(|line| {
            let mut parts = line.splitn(2, ' ');
            let uri = parts.next()?;
            let label = parts.next().map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
            let path_str = uri.strip_prefix("file://")?;
            let decoded = path_str.replace("%20", " ");
            Some(Bookmark {
                path: PathBuf::from(decoded),
                label,
            })
        })
        .collect()
}

pub fn load_bookmarks() -> Vec<Bookmark> {
    let path = xdg_bookmarks_path();
    match std::fs::read_to_string(&path) {
        Ok(content) => parse_bookmarks(&content),
        Err(_) => Vec::new(),
    }
}

pub fn add_bookmark(path: &PathBuf) -> std::io::Result<()> {
    let bm_path = xdg_bookmarks_path();
    let existing = std::fs::read_to_string(&bm_path).unwrap_or_default();
    let uri = format!("file://{}", path.to_string_lossy());
    if !existing.contains(&uri) {
        let line = format!("{}\n", uri);
        std::fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(&bm_path)?
            .write_all(line.as_bytes())?;
    }
    Ok(())
}

pub fn remove_bookmark(path: &PathBuf) -> std::io::Result<()> {
    let bm_path = xdg_bookmarks_path();
    let content = std::fs::read_to_string(&bm_path).unwrap_or_default();
    let uri = format!("file://{}", path.to_string_lossy());
    let new_content: String = content
        .lines()
        .filter(|l| !l.starts_with(&uri))
        .map(|l| format!("{}\n", l))
        .collect();
    std::fs::write(&bm_path, new_content)
}

fn xdg_bookmarks_path() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_default();
    PathBuf::from(home).join(".config/gtk-3.0/bookmarks")
}
