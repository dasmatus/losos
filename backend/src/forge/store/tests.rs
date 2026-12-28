use super::*;

#[test]
fn a_store_sits_beside_its_repository() {
    assert_eq!(
        Stores::beside(Path::new("/r/matus/notes.git")),
        Path::new("/r/matus/notes.speedrun")
    );
    assert_eq!(
        Stores::beside(Path::new("/r/matus/notes.wiki.git")),
        Path::new("/r/matus/notes.wiki.speedrun")
    );
}
