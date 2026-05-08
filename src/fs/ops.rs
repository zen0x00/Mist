use std::path::PathBuf;

#[derive(Debug)]
pub enum OpsError {
    Io(std::io::Error),
    Conflict(PathBuf),
    Trash(String),
}

impl std::fmt::Display for OpsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(e) => write!(f, "IO error: {}", e),
            Self::Conflict(p) => write!(f, "Conflict: {:?} already exists", p),
            Self::Trash(e) => write!(f, "Trash error: {}", e),
        }
    }
}

impl From<std::io::Error> for OpsError {
    fn from(e: std::io::Error) -> Self { Self::Io(e) }
}

pub async fn rename(src: &PathBuf, dst: &PathBuf) -> Result<(), OpsError> {
    if dst.exists() {
        return Err(OpsError::Conflict(dst.clone()));
    }
    tokio::fs::rename(src, dst).await.map_err(OpsError::Io)
}

pub async fn rename_force(src: &PathBuf, dst: &PathBuf) -> Result<(), OpsError> {
    tokio::fs::rename(src, dst).await.map_err(OpsError::Io)
}

pub async fn create_dir(path: &PathBuf) -> Result<(), OpsError> {
    tokio::fs::create_dir(path).await.map_err(OpsError::Io)
}

pub async fn trash(path: &PathBuf) -> Result<(), OpsError> {
    let path = path.clone();
    tokio::task::spawn_blocking(move || {
        ::trash::delete(&path).map_err(|e| OpsError::Trash(e.to_string()))
    })
    .await
    .map_err(|e| OpsError::Io(std::io::Error::new(std::io::ErrorKind::Other, e)))?
}

pub async fn delete_permanently(path: &PathBuf) -> Result<(), OpsError> {
    if path.is_dir() {
        tokio::fs::remove_dir_all(path).await.map_err(OpsError::Io)
    } else {
        tokio::fs::remove_file(path).await.map_err(OpsError::Io)
    }
}

pub async fn copy(src: &PathBuf, dst: &PathBuf) -> Result<u64, OpsError> {
    if dst.exists() {
        return Err(OpsError::Conflict(dst.clone()));
    }
    tokio::fs::copy(src, dst).await.map_err(OpsError::Io)
}

pub async fn move_entry(src: &PathBuf, dst: &PathBuf) -> Result<(), OpsError> {
    if dst.exists() {
        return Err(OpsError::Conflict(dst.clone()));
    }
    match tokio::fs::rename(src, dst).await {
        Ok(()) => Ok(()),
        Err(_) => {
            tokio::fs::copy(src, dst).await.map_err(OpsError::Io)?;
            tokio::fs::remove_file(src).await.map_err(OpsError::Io)
        }
    }
}
