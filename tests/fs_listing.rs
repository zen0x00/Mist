use std::path::PathBuf;

#[tokio::test]
async fn lists_home_directory() {
    let home = std::env::var("HOME").unwrap();
    let entries = mist::fs::listing::list_dir(PathBuf::from(home), false)
        .await
        .unwrap();
    assert!(!entries.is_empty());
}

#[tokio::test]
async fn entries_have_correct_is_dir() {
    let tmp = std::env::temp_dir();
    let entries = mist::fs::listing::list_dir(tmp, false).await.unwrap();
    for e in &entries {
        assert_eq!(e.is_dir, e.path.is_dir(), "is_dir mismatch for {:?}", e.path);
    }
}

#[tokio::test]
async fn nonexistent_path_returns_error() {
    let result = mist::fs::listing::list_dir(
        PathBuf::from("/nonexistent/path/xyz_does_not_exist"), false,
    ).await;
    assert!(result.is_err());
}

#[tokio::test]
async fn dirs_sorted_before_files() {
    let tmp = tempfile::tempdir().unwrap();
    // Create a file first so dir ordering can be tested
    std::fs::write(tmp.path().join("aaa_file.txt"), b"").unwrap();
    std::fs::create_dir(tmp.path().join("zzz_dir")).unwrap();

    let entries = mist::fs::listing::list_dir(tmp.path().to_path_buf(), false)
        .await
        .unwrap();

    // zzz_dir should come before aaa_file.txt even though 'z' > 'a'
    let first = &entries[0];
    assert!(first.is_dir, "first entry should be a directory, got: {}", first.name);
}
