use super::*;

#[test]
fn a_move_keeps_ids_below_and_moves_both_chains() {
    let (_d, s) = store();
    s.mkdir("alice", "from").unwrap();
    s.mkdir("alice", "to").unwrap();
    s.mkdir("alice", "from/dir").unwrap();
    let f = put(&s, "from/dir/f.txt", b"abc").entry;
    let dir = s.stat("alice", "from/dir").unwrap();
    let from_tag = s.stat("alice", "from").unwrap().etag;
    let to_tag = s.stat("alice", "to").unwrap().etag;
    let moved = s
        .rename("alice", "from/dir", "to/dir2", false)
        .unwrap()
        .entry;
    assert_eq!(moved.id, dir.id);
    assert_eq!(moved.etag, dir.etag, "the moved folder keeps its ETag");
    let f2 = s.stat("alice", "to/dir2/f.txt").unwrap();
    assert_eq!(f2.id, f.id);
    assert_ne!(s.stat("alice", "from").unwrap().etag, from_tag);
    assert_ne!(s.stat("alice", "to").unwrap().etag, to_tag);
    assert_eq!(s.stat("alice", "from").unwrap().size, 0);
    assert_eq!(s.stat("alice", "to").unwrap().size, 3);
    assert!(s.disk_path("alice", "to/dir2/f.txt").is_file());
    assert!(matches!(
        s.stat("alice", "from/dir"),
        Err(StoreError::NotFound)
    ));
}

#[test]
fn a_folder_cannot_move_into_itself() {
    let (_d, s) = store();
    s.mkdir("alice", "a").unwrap();
    assert!(matches!(
        s.rename("alice", "a", "a/b", false),
        Err(StoreError::Loop)
    ));
}

#[test]
fn a_move_onto_a_name_needs_overwrite() {
    let (_d, s) = store();
    put(&s, "a.txt", b"a");
    put(&s, "b.txt", b"b");
    assert!(matches!(
        s.rename("alice", "a.txt", "b.txt", false),
        Err(StoreError::Precondition)
    ));
    let w = s.rename("alice", "a.txt", "b.txt", true).unwrap();
    assert!(!w.created);
    assert_eq!(s.read_bytes("alice", "b.txt").unwrap(), b"a");
    assert_eq!(s.trash("alice").unwrap().len(), 1);
}

#[test]
fn a_copy_makes_new_ids() {
    let (_d, s) = store();
    s.mkdir("alice", "a").unwrap();
    let f = put(&s, "a/f.txt", b"abc").entry;
    s.copy("alice", "a", "b", false).unwrap();
    let g = s.stat("alice", "b/f.txt").unwrap();
    assert_ne!(f.id, g.id);
    assert_eq!(s.read_bytes("alice", "b/f.txt").unwrap(), b"abc");
    assert_eq!(s.stat("alice", "").unwrap().size, 6);
}

#[test]
fn delete_goes_to_the_trash_and_restores_with_a_new_id() {
    let (_d, s) = store();
    s.mkdir("alice", "a").unwrap();
    put(&s, "a/f.txt", b"abc");
    let root_tag = s.stat("alice", "").unwrap().etag;
    let t = s.delete("alice", "a", None).unwrap();
    assert_ne!(s.stat("alice", "").unwrap().etag, root_tag);
    assert_eq!(s.stat("alice", "").unwrap().size, 0);
    assert!(s.stat("alice", "a/f.txt").is_err());
    assert_eq!(s.trash("alice").unwrap()[0].original, "a");
    let back = s.restore("alice", t.id, None).unwrap();
    assert_eq!(back.path, "a");
    assert_eq!(s.read_bytes("alice", "a/f.txt").unwrap(), b"abc");
    assert_eq!(
        s.trash("alice").unwrap(),
        [] as [crate::cloud::store::Trashed; 0]
    );
}

#[test]
fn moving_what_is_not_there_leaves_the_destination_alone() {
    let (_d, s) = store();
    put(&s, "keep.txt", b"important");
    assert!(matches!(
        s.rename("alice", "missing.txt", "keep.txt", true),
        Err(StoreError::NotFound)
    ));
    assert_eq!(s.read_bytes("alice", "keep.txt").unwrap(), b"important");
    assert_eq!(
        s.trash("alice").unwrap(),
        [] as [crate::cloud::store::Trashed; 0]
    );
}

#[test]
fn a_folder_is_never_moved_or_copied_onto_its_own_parent() {
    let (_d, s) = store();
    s.mkdir("alice", "a").unwrap();
    s.mkdir("alice", "a/b").unwrap();
    put(&s, "a/b/f.txt", b"inner");
    put(&s, "a/top.txt", b"top");
    assert!(matches!(
        s.rename("alice", "a/b", "a", true),
        Err(StoreError::Loop)
    ));
    assert!(matches!(
        s.copy("alice", "a/b", "a", true),
        Err(StoreError::Loop)
    ));
    assert_eq!(s.read_bytes("alice", "a/b/f.txt").unwrap(), b"inner");
    assert_eq!(s.read_bytes("alice", "a/top.txt").unwrap(), b"top");
    assert_eq!(
        s.trash("alice").unwrap(),
        [] as [crate::cloud::store::Trashed; 0]
    );
}

#[test]
fn a_name_of_the_longest_length_can_be_deleted_and_restored() {
    let (_d, s) = store();
    let name = format!("{}.txt", "n".repeat(251));
    assert_eq!(name.len(), 255);
    put(&s, &name, b"x");
    let t = s.delete("alice", &name, None).unwrap();
    assert!(t.stored.len() <= 255);
    assert!(s.trash_disk_path("alice", &t).exists());
    // The name is taken again before the restore: the new one is made
    // by adding to the old, and must fit as well.
    put(&s, &name, b"y");
    let back = s.restore("alice", t.id, None).unwrap();
    assert!(back.name.len() <= 255);
    assert_eq!(s.read_bytes("alice", &back.path).unwrap(), b"x");
    assert_eq!(s.read_bytes("alice", &name).unwrap(), b"y");
}

#[test]
fn names_with_a_tail_are_cut_on_a_character_boundary() {
    let name = "é".repeat(127);
    assert_eq!(name.len(), 254);
    let cut = with_tail(&name, ".d1762000000");
    assert!(cut.len() <= 255);
    assert!(cut.ends_with(".d1762000000"));
    assert_eq!(with_tail("f.txt", ".d1"), "f.txt.d1");
}

#[test]
fn a_restore_onto_a_taken_name_gets_a_new_one() {
    let (_d, s) = store();
    put(&s, "f.txt", b"old");
    let t = s.delete("alice", "f.txt", None).unwrap();
    put(&s, "f.txt", b"new");
    let back = s.restore("alice", t.id, None).unwrap();
    assert_eq!(back.path, "f (restored).txt");
}

#[test]
fn purge_and_expiry() {
    let (_d, s) = store();
    put(&s, "f.txt", b"x");
    let t = s.delete("alice", "f.txt", None).unwrap();
    assert!(s.trash_disk_path("alice", &t).exists());
    assert_eq!(s.expire_trash("alice", 30).unwrap(), 0);
    assert_eq!(s.expire_trash("alice", -1).unwrap(), 1);
    assert!(!s.trash_disk_path("alice", &t).exists());
}
