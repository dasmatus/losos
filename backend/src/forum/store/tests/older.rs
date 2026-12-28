//! The Forum on a file an older build kept with SQLite.

use super::*;
use crate::older_tables::OlderTables;
use losos_db::Open;

fn older_forum(folder: &Path) -> std::path::PathBuf {
    OlderTables::leave(folder, "forum.sqlite", include_str!("older.sql"))
}

#[test]
fn an_older_builds_rows_come_over_and_its_file_stays() {
    let dir = tempfile::tempdir().unwrap();
    let file = older_forum(dir.path());
    let s = Store::open(&file).unwrap();
    let topic = s.topic(41).unwrap();
    assert_eq!((topic.author().as_str(), topic.pinned()), ("eva", true));
    let posts = s.posts(41, 0).unwrap();
    assert_eq!(posts.len(), 2);
    assert_eq!(posts[0].edited(), Some(1_790_000_350));
    assert_eq!(
        s.topic_by_ref("blog:matus/hello").unwrap().unwrap().id(),
        42
    );
    assert_eq!(*s.article("matus", "hello").unwrap().body(), "First post.");
    assert_eq!(s.display("eva").unwrap(), "Eva Nová");
    assert_eq!(s.due(10).unwrap()[0].attempts(), 2);
    assert_eq!(s.followers("matus").unwrap().len(), 1);
    // The blog keeps its key: another server knows it by that one.
    let keys = s.keys("matus", || panic!("a new key was made")).unwrap();
    assert_eq!(keys, ("the public key".into(), "the private key".into()));
    // Only the sender of a federated reply may take it away.
    let note = "https://social.test/n/1";
    s.delete_remote(note, "https://else.test/users/x").unwrap();
    assert_eq!(s.posts(42, 0).unwrap().len(), 1);
    s.delete_remote(note, "https://social.test/users/zoe")
        .unwrap();
    assert_eq!(s.topic(42).unwrap_err(), Error::NotFound);
    assert_eq!(s.reply(&eva(), 41, "Thanks!").unwrap().id(), 73);
    assert!(OlderTables::beside(&file, ".before-turso").exists());
}

#[test]
fn a_file_from_before_the_last_schema_step_gets_it() {
    let dir = tempfile::tempdir().unwrap();
    let first = format!("{} PRAGMA user_version = 1;", Migration::First.sql());
    let file = OlderTables::leave(dir.path(), "forum.sqlite", &first);
    let s = Store::open(&file).unwrap();
    let topic = s
        .start_topic(&eva(), "general", "First", "Hello")
        .unwrap()
        .id();
    let ana = Some(ana_note());
    s.reply_as(&eva(), topic, "Hi", ana).unwrap();
    s.delete_remote(ana_note().note(), ana_note().actor())
        .unwrap();
}

#[test]
fn a_copy_is_taken_while_the_forum_runs() {
    let dir = tempfile::tempdir().unwrap();
    let s = Store::open(&older_forum(dir.path())).unwrap();
    s.reply(&eva(), 41, "Just now").unwrap();
    let copy = dir.path().join("copy.sqlite");
    Open::new()
        .copy(&dir.path().join("forum.sqlite"), &copy)
        .unwrap();
    s.reply(&eva(), 41, "After the copy").unwrap();
    let restored = Store::open(&copy).unwrap();
    let last = restored.posts(41, 0).unwrap().pop().unwrap();
    assert_eq!(*last.body(), "Just now");
}
