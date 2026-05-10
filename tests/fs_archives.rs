use std::io::Write;

fn create_test_zip(path: &std::path::Path) {
    let file = std::fs::File::create(path).unwrap();
    let mut zip = zip::ZipWriter::new(file);
    zip.start_file("hello.txt", zip::write::SimpleFileOptions::default()).unwrap();
    zip.write_all(b"hello world").unwrap();
    zip.start_file("subdir/world.txt", zip::write::SimpleFileOptions::default()).unwrap();
    zip.write_all(b"world").unwrap();
    zip.finish().unwrap();
}

#[tokio::test]
async fn list_zip_entries() {
    let tmp = tempfile::tempdir().unwrap();
    let zip_path = tmp.path().join("test.zip");
    create_test_zip(&zip_path);

    let entries = files_app::fs::archives::list_archive(&zip_path).await.unwrap();
    assert_eq!(entries.len(), 2);
    assert!(entries.iter().any(|e| e.name == "hello.txt"));
}

#[tokio::test]
async fn extract_zip() {
    let tmp = tempfile::tempdir().unwrap();
    let zip_path = tmp.path().join("test.zip");
    create_test_zip(&zip_path);
    let out_dir = tmp.path().join("extracted");
    std::fs::create_dir(&out_dir).unwrap();

    files_app::fs::archives::extract_archive(&zip_path, &out_dir).await.unwrap();
    assert!(out_dir.join("hello.txt").exists());
}
