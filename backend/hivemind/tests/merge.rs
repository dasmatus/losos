//! Writes made apart on two boxes merge without losing any.

mod common;

use common::{Boxes, TestHive};
use losos_hivemind::{BoxNames, Kind, Leaf, ObjectId, Store};

struct Names;

impl BoxNames for Names {
    fn name_of(&self, box_id: u64) -> String {
        format!("box{box_id}")
    }
}

struct Case;

impl Case {
    fn put(hive: &mut TestHive, root: &ObjectId, path: &[&str], body: &[u8]) -> ObjectId {
        let id = hive.write_file(body).expect("write");
        let size = body.len() as u64;
        hive.change(
            root,
            path,
            Leaf::Put {
                kind: Kind::File,
                id,
                size,
            },
        )
        .expect("change")
    }

    fn share(from: &TestHive, to: &mut TestHive) {
        for (id, sealed) in from.store().objects() {
            to.store_mut().put(*id, sealed.clone()).expect("put");
        }
    }

    fn names(hive: &TestHive, root: &ObjectId, dir: &str) -> Vec<String> {
        let folder = hive
            .lookup(root, &[dir])
            .expect("lookup")
            .expect("dir")
            .id();
        let entries = hive.entries(&folder).expect("entries");
        entries
            .into_iter()
            .filter(|e| !e.deleted())
            .map(losos_hivemind::Entry::into_name)
            .collect()
    }

    fn base() -> (TestHive, TestHive, ObjectId) {
        let mut a = Boxes::hive(1);
        let empty = a.empty_tree().expect("root");
        let root = Case::put(&mut a, &empty, &["notes", "plan.md"], b"first");
        let mut b = Boxes::hive(2);
        Case::share(&a, &mut b);
        (a, b, root)
    }
}

#[test]
fn edits_to_different_files_both_stay() {
    let (mut a, mut b, root) = Case::base();
    let ra = Case::put(&mut a, &root, &["notes", "a.md"], b"from a");
    let rb = Case::put(&mut b, &root, &["notes", "b.md"], b"from b");
    Case::share(&b, &mut a);
    let merged = a.merge_trees(&ra, &rb, &Names).expect("merge");
    assert_eq!(
        Case::names(&a, &merged, "notes"),
        ["a.md", "b.md", "plan.md"]
    );
}

#[test]
fn one_file_edited_on_both_keeps_both() {
    let (mut a, mut b, root) = Case::base();
    let ra = Case::put(&mut a, &root, &["notes", "plan.md"], b"a's plan");
    let rb = Case::put(&mut b, &root, &["notes", "plan.md"], b"b's plan");
    Case::share(&b, &mut a);
    let merged = a.merge_trees(&ra, &rb, &Names).expect("merge");
    assert_eq!(
        Case::names(&a, &merged, "notes"),
        ["plan (from box1).md", "plan.md"]
    );
    let copy = a
        .lookup(&merged, &["notes", "plan (from box1).md"])
        .expect("l")
        .expect("copy");
    assert_eq!(a.read_file(&copy.id()).expect("read"), b"a's plan");
}

#[test]
fn an_edit_wins_over_a_concurrent_delete() {
    let (mut a, mut b, root) = Case::base();
    let ra = a
        .change(&root, &["notes", "plan.md"], Leaf::Delete)
        .expect("delete");
    let rb = Case::put(&mut b, &root, &["notes", "plan.md"], b"kept");
    Case::share(&b, &mut a);
    let merged = a.merge_trees(&ra, &rb, &Names).expect("merge");
    let kept = a
        .lookup(&merged, &["notes", "plan.md"])
        .expect("l")
        .expect("kept");
    assert_eq!(a.read_file(&kept.id()).expect("read"), b"kept");
}

#[test]
fn a_delete_after_an_edit_stays_deleted() {
    let (mut a, mut b, root) = Case::base();
    let edited = Case::put(&mut a, &root, &["notes", "plan.md"], b"edited");
    Case::share(&a, &mut b);
    let gone = b
        .change(&edited, &["notes", "plan.md"], Leaf::Delete)
        .expect("delete");
    Case::share(&b, &mut a);
    let merged = a.merge_trees(&edited, &gone, &Names).expect("merge");
    assert_eq!(a.lookup(&merged, &["notes", "plan.md"]), Ok(None));
}

#[test]
fn merging_is_the_same_from_either_side() {
    let (mut a, mut b, root) = Case::base();
    let ra = Case::put(&mut a, &root, &["notes", "x.md"], b"x");
    let rb = Case::put(&mut b, &root, &["notes", "y.md"], b"y");
    Case::share(&b, &mut a);
    Case::share(&a, &mut b);
    let on_a = a.merge_trees(&ra, &rb, &Names).expect("a");
    let on_b = b.merge_trees(&rb, &ra, &Names).expect("b");
    assert_eq!(on_a, on_b, "the same root, whichever box merged");
    assert_eq!(
        Case::names(&a, &on_a, "notes"),
        Case::names(&b, &on_b, "notes")
    );
}
