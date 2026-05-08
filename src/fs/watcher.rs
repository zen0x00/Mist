use std::path::PathBuf;
use notify::{Event, RecommendedWatcher, RecursiveMode, Watcher};
use async_channel::Sender;

pub struct DirWatcher {
    _inner: RecommendedWatcher,
}

pub fn watch_dir(
    path: PathBuf,
    tx: Sender<PathBuf>,
) -> Result<DirWatcher, notify::Error> {
    let mut watcher = notify::recommended_watcher(move |res: notify::Result<Event>| {
        if let Ok(event) = res {
            for path in event.paths {
                // Best-effort send; if channel is full or closed, skip
                let _ = tx.try_send(path);
            }
        }
    })?;

    watcher.watch(&path, RecursiveMode::NonRecursive)?;

    Ok(DirWatcher { _inner: watcher })
}
