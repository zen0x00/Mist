#[tokio::test]
async fn rename_file() {
    let tmp = tempfile::tempdir().unwrap();
    let src = tmp.path().join("original.txt");
    std::fs::write(&src, b"hello").unwrap();
    let dst = tmp.path().join("renamed.txt");

    files_app::fs::ops::rename(&src, &dst).await.unwrap();

    assert!(!src.exists());
    assert!(dst.exists());
}

#[tokio::test]
async fn create_directory() {
    let tmp = tempfile::tempdir().unwrap();
    let new_dir = tmp.path().join("new_folder");

    files_app::fs::ops::create_dir(&new_dir).await.unwrap();

    assert!(new_dir.is_dir());
}

#[tokio::test]
async fn rename_conflict_returns_error() {
    let tmp = tempfile::tempdir().unwrap();
    let src = tmp.path().join("a.txt");
    let dst = tmp.path().join("b.txt");
    std::fs::write(&src, b"a").unwrap();
    std::fs::write(&dst, b"b").unwrap();

    let result = files_app::fs::ops::rename(&src, &dst).await;
    assert!(result.is_err());
}

#[tokio::test]
async fn delete_permanently_file() {
    let tmp = tempfile::tempdir().unwrap();
    let file = tmp.path().join("to_delete.txt");
    std::fs::write(&file, b"bye").unwrap();

    files_app::fs::ops::delete_permanently(&file).await.unwrap();

    assert!(!file.exists());
}
