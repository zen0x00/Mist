use std::path::PathBuf;
use std::time::Duration;

#[tokio::test]
async fn watcher_detects_file_creation() {
    let tmp = tempfile::tempdir().unwrap();
    let (tx, rx) = async_channel::bounded::<PathBuf>(16);

    let _watcher = files_app::fs::watcher::watch_dir(tmp.path().to_path_buf(), tx).unwrap();

    // Create a file
    let file_path = tmp.path().join("test.txt");
    std::fs::write(&file_path, b"hello").unwrap();

    // Should receive notification within 2 seconds
    let notified = tokio::time::timeout(Duration::from_secs(2), rx.recv()).await;
    assert!(notified.is_ok(), "no notification received within 2s");
}
