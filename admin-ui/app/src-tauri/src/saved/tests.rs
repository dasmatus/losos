use super::*;

#[test]
fn a_missing_file_is_an_empty_list() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(load(&dir.path().join("boxes.json")), Vec::new());
}

#[test]
fn remember_puts_the_newest_first_and_replaces_the_same_url() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("boxes.json");
    let a = "https://a.local";
    let b = "https://b.local";
    remember(&path, a, Some("old".to_string())).unwrap();
    remember(&path, b, None).unwrap();
    remember(&path, a, Some("new".to_string())).unwrap();
    assert_eq!(
        load(&path),
        vec![
            Saved {
                url: a.to_string(),
                pin: Some("new".to_string()),
            },
            Saved {
                url: b.to_string(),
                pin: None,
            },
        ]
    );
}

#[test]
fn a_garbage_file_is_an_empty_list() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("boxes.json");
    std::fs::write(&path, "not json at all").unwrap();
    assert_eq!(load(&path), Vec::new());
}
