use super::*;

fn store() -> (tempfile::TempDir, Directory) {
    let dir = tempfile::tempdir().unwrap();
    let store = Directory::new(dir.path().join("directory.json"));
    (dir, store)
}

#[test]
fn a_token_reads_as_its_computer_and_keeps_only_a_hash() {
    let (_dir, store) = store();
    let (token, joined) = store.join(" ada-laptop ", Some("matus"), 100).unwrap();
    assert!(token.starts_with("losos_dir_"));
    assert!(DirectoryToken::is_one(&token));
    let found = store.check(&token, 200).unwrap();
    assert_eq!(*found.device(), "ada-laptop");
    assert_eq!(found.joined_by().as_deref(), Some("matus"));
    assert_eq!(*found.id(), *joined.id());
}

#[test]
fn a_wrong_or_misshapen_token_is_nobody() {
    let (_dir, store) = store();
    let (token, _) = store.join("laptop", None, 100).unwrap();
    let mut wrong = token.clone();
    let last = wrong.pop().unwrap();
    wrong.push(if last == '0' { '1' } else { '0' });
    assert!(store.check(&wrong, 200).is_none());
    assert!(store.check("losos_dir_zz", 200).is_none());
    assert!(store.check("losos_pat_00000000_0", 200).is_none());
    let file = std::fs::read_to_string(store.path()).unwrap();
    assert!(!file.contains(&token), "the token itself is never written");
}

#[test]
fn joining_again_under_the_same_name_replaces_the_old_token() {
    let (_dir, store) = store();
    let (old, _) = store.join("laptop", None, 100).unwrap();
    let (new, _) = store.join("laptop", None, 200).unwrap();
    assert!(store.check(&old, 300).is_none());
    assert!(store.check(&new, 300).is_some());
    assert_eq!(store.list().unwrap().len(), 1);
}

#[test]
fn a_computer_taken_out_stops_reading() {
    let (_dir, store) = store();
    let (token, joined) = store.join("laptop", None, 100).unwrap();
    store.remove(joined.id()).unwrap();
    assert!(store.check(&token, 200).is_none());
    assert!(matches!(
        store.remove(joined.id()),
        Err(DirectoryError::NotFound)
    ));
}

#[test]
fn a_bad_name_is_refused() {
    let (_dir, store) = store();
    assert!(matches!(
        store.join("a/b", None, 1),
        Err(DirectoryError::Invalid(_))
    ));
}

#[test]
fn use_is_written_back_now_and_then() {
    let (_dir, store) = store();
    let (token, _) = store.join("laptop", None, 100).unwrap();
    store.check(&token, 1_000).unwrap();
    store.check(&token, 1_010).unwrap();
    assert_eq!(store.list().unwrap()[0].last_used(), Some(1_000));
    store.check(&token, 1_000 + 300).unwrap();
    assert_eq!(store.list().unwrap()[0].last_used(), Some(1_000 + 300));
}

#[test]
fn a_bad_name_or_token_is_refused_before_the_file_is_read() {
    let (_dir, store) = store();
    std::fs::write(store.path(), "not json").unwrap();
    assert!(matches!(
        store.join("a/b", None, 100),
        Err(DirectoryError::Invalid(_))
    ));
    assert!(matches!(
        store.join("laptop", None, 100),
        Err(DirectoryError::Io(_))
    ));
    assert!(store.check("losos_dir_zz", 200).is_none());
}
