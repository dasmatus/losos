use super::*;
mod disk;
mod moves;

fn store() -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().unwrap();
    let s = Store::open(dir.path()).unwrap();
    s.ensure_home("alice").unwrap();
    (dir, s)
}

fn put(s: &Store, path: &str, body: &[u8]) -> Written {
    s.write_bytes("alice", path, body).unwrap()
}

#[test]
fn paths_are_cleaned_and_bad_names_refused() {
    assert_eq!(clean_path("/a//b/").unwrap(), "a/b");
    assert_eq!(clean_path("").unwrap(), "");
    assert!(clean_path("a/../b").is_err());
    assert!(clean_path("a/./b").is_err());
    assert!(clean_path("a/ b").is_err());
    assert!(valid_owner("notshared"));
    assert!(!valid_owner("../x"));
    assert!(!valid_owner("Alice"));
}

#[test]
fn office_documents_are_text() {
    assert_eq!(mime_for("Plan.paper", false), "text/vnd.losos.paper");
    assert_eq!(mime_for("Talk.SLIDES", false), "text/vnd.losos.slides");
    assert_eq!(mime_for("Title.TMPLT", false), "text/vnd.losos.tmplt");
    assert_eq!(
        mime_for("Plan.paperx", false),
        "application/vnd.losos.paper+tar+xz"
    );
    assert_eq!(
        mime_for("Talk.SLIDESX", false),
        "application/vnd.losos.slides+tar+xz"
    );
    assert_eq!(
        mime_for("Title.tmpltx", false),
        "application/vnd.losos.tmplt+tar+xz"
    );
    assert_eq!(mime_for("Notes.md", false), "text/markdown");
}

#[test]
fn a_write_changes_every_etag_up_to_the_root() {
    let (_d, s) = store();
    s.mkdir("alice", "a").unwrap();
    s.mkdir("alice", "a/b").unwrap();
    s.mkdir("alice", "c").unwrap();
    let before: Vec<String> = ["", "a", "a/b", "c"]
        .iter()
        .map(|p| s.stat("alice", p).unwrap().etag)
        .collect();
    put(&s, "a/b/f.txt", b"hello");
    let after: Vec<String> = ["", "a", "a/b", "c"]
        .iter()
        .map(|p| s.stat("alice", p).unwrap().etag)
        .collect();
    assert_ne!(before[0], after[0]);
    assert_ne!(before[1], after[1]);
    assert_ne!(before[2], after[2]);
    assert_eq!(before[3], after[3], "a sibling folder keeps its ETag");
    assert_eq!(s.stat("alice", "").unwrap().size, 5);
    assert_eq!(s.stat("alice", "a").unwrap().size, 5);
}

#[test]
fn an_overwrite_keeps_the_id_and_changes_the_etag() {
    let (_d, s) = store();
    let one = put(&s, "f.txt", b"one").entry;
    let two = put(&s, "f.txt", b"two two");
    assert!(!two.created);
    assert_eq!(one.id, two.entry.id);
    assert_ne!(one.etag, two.entry.etag);
    assert_eq!(two.entry.size, 7);
    assert_eq!(s.read_bytes("alice", "f.txt").unwrap(), b"two two");
    let versions = s.versions("alice", "f.txt").unwrap();
    assert_eq!(versions.len(), 1);
    assert_eq!(versions[0].size, 3);
}

#[test]
fn if_match_guards_an_overwrite() {
    let (_d, s) = store();
    let e = put(&s, "f.txt", b"one").entry;
    let temp = s.temp_file("alice").unwrap();
    let r = s.commit_file(
        "alice",
        "f.txt",
        temp,
        Commit {
            if_match: Some("nope"),
            ..Commit::default()
        },
    );
    assert!(matches!(r, Err(StoreError::Precondition)));
    let temp = s.temp_file("alice").unwrap();
    let r = s.commit_file(
        "alice",
        "f.txt",
        temp,
        Commit {
            if_match: Some(&e.etag),
            ..Commit::default()
        },
    );
    assert!(r.is_ok());
    let temp = s.temp_file("alice").unwrap();
    let r = s.commit_file(
        "alice",
        "f.txt",
        temp,
        Commit {
            if_none_match_any: true,
            ..Commit::default()
        },
    );
    assert!(matches!(r, Err(StoreError::Precondition)));
}

#[test]
fn a_write_into_a_missing_folder_is_a_conflict() {
    let (_d, s) = store();
    let temp = s.temp_file("alice").unwrap();
    let r = s.commit_file(
        "alice",
        "nope/f.txt",
        temp,
        Commit {
            ..Commit::default()
        },
    );
    assert!(matches!(r, Err(StoreError::Conflict)));
}
