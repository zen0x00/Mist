#[tokio::test]
async fn copy_file() {
    let tmp = tempfile::tempdir().unwrap();
    let src = tmp.path().join("src.txt");
    std::fs::write(&src, b"hello world").unwrap();
    let dst = tmp.path().join("dst.txt");

    let bytes = files_app::fs::ops::copy(&src, &dst).await.unwrap();
    assert_eq!(bytes, 11);
    assert_eq!(std::fs::read_to_string(&dst).unwrap(), "hello world");
    assert!(src.exists()); // src still exists after copy
}

#[tokio::test]
async fn move_file() {
    let tmp = tempfile::tempdir().unwrap();
    let src = tmp.path().join("src.txt");
    std::fs::write(&src, b"hello").unwrap();
    let dst = tmp.path().join("dst.txt");

    files_app::fs::ops::move_entry(&src, &dst).await.unwrap();
    assert!(!src.exists());
    assert!(dst.exists());
}

#[tokio::test]
async fn copy_conflict_returns_error() {
    let tmp = tempfile::tempdir().unwrap();
    let src = tmp.path().join("src.txt");
    let dst = tmp.path().join("dst.txt");
    std::fs::write(&src, b"a").unwrap();
    std::fs::write(&dst, b"b").unwrap();

    let result = files_app::fs::ops::copy(&src, &dst).await;
    assert!(result.is_err());
}
