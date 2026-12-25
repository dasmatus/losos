use super::*;

#[test]
fn mark_ids_are_plain_names() {
    assert!(plain_anchor("c-01a2b3"));
    assert!(!plain_anchor(""));
    assert!(!plain_anchor("bad id"));
    assert!(!plain_anchor("../42"));
}

#[test]
fn rooms_remember_one_room_per_document() {
    let dir = tempfile::tempdir().unwrap();
    let rooms = Rooms::at(dir.path().join("office-rooms.json"));
    assert_eq!(rooms.get(42), None);
    rooms.set(42, "!a:box.example").unwrap();
    rooms.set(7, "!b:box.example").unwrap();
    assert_eq!(rooms.get(42).as_deref(), Some("!a:box.example"));
    assert_eq!(rooms.get(7).as_deref(), Some("!b:box.example"));
    assert_eq!(rooms.all().len(), 2);
    assert_eq!(
        rooms.all().get(&42).map(String::as_str),
        Some("!a:box.example")
    );
}
