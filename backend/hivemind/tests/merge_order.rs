//! Three boxes editing one file apart end with the same folder whatever
//! order their versions meet in, and a conflict copy never takes the
//! name of a file that is already there.

mod common;

use common::{Boxes, TestHive};
use losos_hivemind::{BoxNames, Kind, Leaf, ObjectId, Store};

struct Names;

impl BoxNames for Names {
    fn name_of(&self, box_id: u64) -> String {
        format!("box{box_id}")
    }
}

struct Three;

impl Three {
    fn put(hive: &mut TestHive, root: &ObjectId, name: &str, body: &[u8]) -> ObjectId {
        let id = hive.write_file(body).expect("write");
        let leaf = Leaf::Put {
            kind: Kind::File,
            id,
            size: body.len() as u64,
        };
        hive.change(root, &[name], leaf).expect("change")
    }

    fn share(from: &TestHive, to: &mut TestHive) {
        for (id, sealed) in from.store().objects() {
            to.store_mut().put(*id, sealed.clone()).expect("put");
        }
    }

    fn names(hive: &TestHive, root: &ObjectId) -> Vec<String> {
        let entries = hive.entries(root).expect("entries");
        entries
            .into_iter()
            .map(losos_hivemind::Entry::into_name)
            .collect()
    }

    /// One base, then box n writes `plan.md` apart; all objects on box 1.
    fn apart(base: &[&str]) -> (TestHive, [ObjectId; 3]) {
        let mut one = Boxes::hive(1);
        let mut root = one.empty_tree().expect("root");
        for name in base {
            root = Self::put(&mut one, &root, name, name.as_bytes());
        }
        let mut roots = [root; 3];
        for (n, slot) in roots.iter_mut().enumerate() {
            let mut other = Boxes::hive(n as u64 + 1);
            Self::share(&one, &mut other);
            *slot = Self::put(&mut other, &root, "plan.md", format!("by {n}").as_bytes());
            Self::share(&other, &mut one);
        }
        (one, roots)
    }
}

#[test]
fn the_order_of_merging_does_not_matter() {
    let (mut hive, [r1, r2, r3]) = Three::apart(&["plan.md"]);
    let left = hive.merge_trees(&r1, &r2, &Names).expect("1+2");
    let left = hive.merge_trees(&left, &r3, &Names).expect("+3");
    let right = hive.merge_trees(&r2, &r3, &Names).expect("2+3");
    let right = hive.merge_trees(&r1, &right, &Names).expect("1+");
    assert_eq!(left, right);
    assert_eq!(
        Three::names(&hive, &left),
        ["plan (from box1).md", "plan (from box2).md", "plan.md"]
    );
}

#[test]
fn a_conflict_copy_does_not_hide_a_file() {
    let (mut hive, [r1, r2, _]) = Three::apart(&["plan.md", "plan (from box1).md"]);
    let merged = hive.merge_trees(&r1, &r2, &Names).expect("merge");
    assert_eq!(
        Three::names(&hive, &merged),
        ["plan (from box1) 2.md", "plan (from box1).md", "plan.md"]
    );
}
