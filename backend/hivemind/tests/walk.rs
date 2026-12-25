//! The lazy fetch asks for each object once and opens a file only
//! where the asked path ends.

mod common;

use common::{Boxes, TestHive};
use losos_hivemind::{Kind, Leaf, ObjectId, Scope, Store, Walk};

struct Fetch;

impl Fetch {
    /// Every id the walk asked for, in order.
    fn asked(from: &TestHive, to: &mut TestHive, root: ObjectId, scope: Scope) -> Vec<ObjectId> {
        let mut walk = Walk::new(root, scope);
        let mut asked = Vec::new();
        loop {
            let wants = walk.wants(to).expect("walk");
            if wants.is_empty() {
                return asked;
            }
            for id in wants {
                asked.push(id);
                let sealed = from.store().get(&id).expect("home holds it");
                walk.receive(to, id, sealed).expect("checks out");
            }
        }
    }

    /// `docs/zeros.bin`: a file whose chunks are all the same.
    fn home() -> (TestHive, ObjectId) {
        let mut home = Boxes::hive(1);
        let empty = home.empty_tree().expect("root");
        let id = home.write_file(&vec![0; 200_000]).expect("write");
        let leaf = Leaf::Put {
            kind: Kind::File,
            id,
            size: 200_000,
        };
        let root = home
            .change(&empty, &["docs", "zeros.bin"], leaf)
            .expect("change");
        (home, root)
    }
}

#[test]
fn a_repeated_chunk_is_asked_for_once() {
    let (home, root) = Fetch::home();
    for scope in [
        Scope::Everything,
        Scope::Path(vec!["docs".into(), "zeros.bin".into()]),
    ] {
        let asked = Fetch::asked(&home, &mut Boxes::hive(2), root, scope);
        let mut unique = asked.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(asked.len(), unique.len(), "asked twice: {asked:?}");
        assert!(
            asked.len() <= 5,
            "root, docs, file and its chunks: {asked:?}"
        );
    }
}

#[test]
fn a_path_through_a_file_opens_no_chunks() {
    let (home, root) = Fetch::home();
    let path = vec!["docs".into(), "zeros.bin".into(), "old.txt".into()];
    let asked = Fetch::asked(&home, &mut Boxes::hive(2), root, Scope::Path(path));
    assert_eq!(asked.len(), 3, "root, docs and the file, no chunks");
}
