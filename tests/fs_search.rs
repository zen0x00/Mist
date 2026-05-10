use std::path::PathBuf;

#[tokio::test]
async fn search_finds_file_by_name() {
    let tmp = tempfile::tempdir().unwrap();
    std::fs::write(tmp.path().join("hello.txt"), b"").unwrap();
    std::fs::create_dir(tmp.path().join("subdir")).unwrap();
    std::fs::write(tmp.path().join("subdir").join("hello_world.rs"), b"").unwrap();
    std::fs::write(tmp.path().join("other.txt"), b"").unwrap();

    let results = files_app::fs::search::search(tmp.path().to_path_buf(), "hello".to_string())
        .await;

    assert_eq!(results.len(), 2);
    assert!(results.iter().any(|e| e.name.contains("hello")));
}

#[tokio::test]
async fn search_is_case_insensitive() {
    let tmp = tempfile::tempdir().unwrap();
    std::fs::write(tmp.path().join("Hello.txt"), b"").unwrap();

    let results = files_app::fs::search::search(tmp.path().to_path_buf(), "hello".to_string())
        .await;
    assert_eq!(results.len(), 1);
}
