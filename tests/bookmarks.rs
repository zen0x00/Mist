use std::path::PathBuf;

#[test]
fn parse_xdg_bookmarks() {
    let content = "file:///home/user/Documents My Docs\nfile:///home/user/Projects\n";
    let result = files_app::bookmarks::parse_bookmarks(content);
    assert_eq!(result.len(), 2);
    assert_eq!(result[0].path, PathBuf::from("/home/user/Documents"));
    assert_eq!(result[0].label, Some("My Docs".to_string()));
    assert_eq!(result[1].path, PathBuf::from("/home/user/Projects"));
    assert_eq!(result[1].label, None);
}

#[test]
fn empty_bookmarks_file() {
    let result = files_app::bookmarks::parse_bookmarks("");
    assert!(result.is_empty());
}
