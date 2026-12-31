use super::Key;
use crate::record::Record;

fn volume(id: &str) -> Record {
    Record::build()
        .name("notshared.db".into())
        .id(id.into())
        .blocks(1)
        .boxes(vec!["alpha".into()])
        .sealed(true)
        .done()
}

#[test]
fn each_volume_has_a_key_of_its_own_from_the_recovery_code() {
    let folder = tempfile::tempdir().expect("folder");
    let file = folder.path().join("code");
    assert!(Key::of(&volume("s1"), &file).is_err(), "no code yet");
    std::fs::write(&file, "\n").expect("write");
    assert!(Key::of(&volume("s1"), &file).is_err(), "an empty one");
    let key = |code: &str, id: &str| {
        std::fs::write(&file, code).expect("write");
        Key::of(&volume(id), &file).expect("a key").bytes().to_vec()
    };
    let one = key("abc\n", "s1");
    assert_eq!(one.len(), 64);
    assert_ne!(one[..32], one[32..], "XTS wants two keys");
    assert_eq!(one, key("abc", "s1"), "the line end is no part of it");
    assert_ne!(one, key("abc", "s2"));
    assert_ne!(one, key("abd", "s1"));
}
