use std::path::PathBuf;
use crate::fs::FileEntry;

#[derive(Debug)]
pub enum ArchiveError {
    Io(std::io::Error),
    UnsupportedFormat(String),
    Zip(zip::result::ZipError),
}

impl From<std::io::Error> for ArchiveError {
    fn from(e: std::io::Error) -> Self { Self::Io(e) }
}
impl From<zip::result::ZipError> for ArchiveError {
    fn from(e: zip::result::ZipError) -> Self { Self::Zip(e) }
}
impl std::fmt::Display for ArchiveError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(e) => write!(f, "IO: {}", e),
            Self::UnsupportedFormat(s) => write!(f, "Unsupported format: {}", s),
            Self::Zip(e) => write!(f, "Zip error: {}", e),
        }
    }
}

pub async fn list_archive(path: &PathBuf) -> Result<Vec<FileEntry>, ArchiveError> {
    let path = path.clone();
    tokio::task::spawn_blocking(move || {
        let ext = path.extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase();
        match ext.as_str() {
            "zip" => list_zip(&path),
            _ => Err(ArchiveError::UnsupportedFormat(ext)),
        }
    })
    .await
    .map_err(|e| ArchiveError::Io(std::io::Error::new(std::io::ErrorKind::Other, e)))?
}

fn list_zip(path: &PathBuf) -> Result<Vec<FileEntry>, ArchiveError> {
    let file = std::fs::File::open(path)?;
    let mut archive = zip::ZipArchive::new(file)?;
    let mut entries = Vec::new();

    for i in 0..archive.len() {
        let entry = archive.by_index(i)?;
        let name = entry.name().to_string();
        // Skip directory entries ending in /
        if name.ends_with('/') {
            continue;
        }
        let file_name = std::path::Path::new(&name)
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or(name.clone());
        entries.push(FileEntry {
            name: file_name,
            path: path.join(&name),
            is_dir: false,
            size: entry.size(),
            modified: None,
            is_symlink: false,
            is_broken_symlink: false,
        });
    }
    Ok(entries)
}

pub async fn extract_archive(
    archive_path: &PathBuf,
    output_dir: &PathBuf,
) -> Result<(), ArchiveError> {
    let archive_path = archive_path.clone();
    let output_dir = output_dir.clone();
    tokio::task::spawn_blocking(move || {
        let ext = archive_path.extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase();
        match ext.as_str() {
            "zip" => extract_zip(&archive_path, &output_dir),
            _ => Err(ArchiveError::UnsupportedFormat(ext)),
        }
    })
    .await
    .map_err(|e| ArchiveError::Io(std::io::Error::new(std::io::ErrorKind::Other, e)))?
}

fn extract_zip(archive_path: &PathBuf, output_dir: &PathBuf) -> Result<(), ArchiveError> {
    let file = std::fs::File::open(archive_path)?;
    let mut archive = zip::ZipArchive::new(file)?;
    archive.extract(output_dir)?;
    Ok(())
}
