use super::*;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

fn cursor(clock: u32, json: &str) -> Cursor {
    Cursor {
        clock,
        json: json.into(),
    }
}

#[test]
fn a_cursor_belongs_to_the_peer_that_first_sent_it() {
    let mut presence = Presence::default();
    assert!(presence.take(1, 7, &cursor(1, "alice")));
    assert!(!presence.take(1, 7, &cursor(1, "again")), "no news");
    assert!(!presence.take(2, 7, &cursor(5, "mallory")));
    assert!(!presence.take(2, 7, &cursor(6, "null")));
    let all: Vec<_> = presence.all().collect();
    assert_eq!(all, [(7, cursor(1, "alice"))]);
    assert_eq!(presence.leave(2), []);
    assert_eq!(presence.leave(1), [(7, cursor(2, "null"))]);
    assert!(presence.is_empty());
}

#[test]
fn saved_names_and_the_copies_among_them() {
    let copy = DocKey::Copy("abc123".into(), 7);
    assert_eq!(DocKey::File(4).file_name("base"), "f4.base");
    assert_eq!(copy.file_name("ydoc"), "cabc123-7.ydoc");
    assert_eq!(DocKey::copy_named("abc123", "cabc123-7.ydoc"), Some(7));
    assert_eq!(DocKey::copy_named("abc", "cabc123-7.ydoc"), None);
    assert_eq!(DocKey::copy_named("abc123", "cabc123-7.tmp"), None);
    assert!(copy.valid() && !DocKey::Copy("../x".into(), 1).valid());
    assert!(!DocKey::Copy(String::new(), 1).valid());
}

#[test]
fn only_text_of_a_size_opens() {
    let limit = Limit::Text.get();
    let mut info = FileInfo {
        id: 1,
        owner: "alice".into(),
        name: "talk.paperx".into(),
        parent: None,
        folder: false,
        size: limit as u64 + 1,
        etag: "e1".into(),
    };
    assert_eq!(info.openable(None), Err(Unopenable::TooLarge));
    assert_eq!(info.openable(Some(limit * 2)), Ok(()));
    info.folder = true;
    assert_eq!(info.openable(None), Err(Unopenable::Folder));
    assert_eq!(FileInfo::text(vec![0xff]), Err(Unopenable::NotText));
    assert_eq!(FileInfo::text(vec![b'a', 0]), Err(Unopenable::NotText));
    assert_eq!(
        FileInfo::text(vec![b'x'; limit + 1]),
        Err(Unopenable::TooLarge)
    );
    assert_eq!(FileInfo::text(b"hi".to_vec()), Ok("hi".into()));
}
