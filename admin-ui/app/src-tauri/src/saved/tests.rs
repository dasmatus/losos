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

#[test]
fn the_box_opened_last_is_the_last_one() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("boxes.json");
    assert_eq!(Saved::last(&path), None);
    remember(&path, "https://a.local", None).unwrap();
    remember(&path, "https://b.local", Some("ab".into())).unwrap();
    assert_eq!(Saved::last(&path).as_deref(), Some("https://b.local"));
    remember(&path, "https://a.local", None).unwrap();
    assert_eq!(Saved::last(&path).as_deref(), Some("https://a.local"));
}
