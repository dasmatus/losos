//! The lazy fetch and the delta push move only what is needed.

mod common;

use common::{Boxes, TestHive};

struct Text;

impl Text {
    /// Pseudo-random text that does not compress or repeat, so chunk
    /// counts are honest.
    fn of(len: usize, seed: u64) -> Vec<u8> {
        let mut x = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1;
        (0..len)
            .map(|_| {
                x ^= x << 13;
                x ^= x >> 7;
                x ^= x << 17;
                b'a' + u8::try_from(x % 26).unwrap_or(0)
            })
            .collect()
    }
}
use losos_hivemind::{Error, Head, Kind, Leaf, ObjectId, Receiver, Scope, Step, Store, Walk};

struct Trip;

impl Trip {
    fn fetch(from: &TestHive, to: &mut TestHive, root: ObjectId, scope: Scope) -> usize {
        let mut walk = Walk::new(root, scope);
        let mut asked = 0;
        loop {
            let wants = walk.wants(to).expect("walk");
            if wants.is_empty() {
                return asked;
            }
            for id in wants {
                asked += 1;
                let sealed = from.store().get(&id).expect("home holds it");
                walk.receive(to, id, sealed).expect("checks out");
            }
        }
    }

    fn home_with_files() -> (TestHive, ObjectId) {
        let mut home = Boxes::hive(1);
        let mut root = home.empty_tree().expect("root");
        for (i, name) in ["a.txt", "b.txt", "c.txt"].iter().enumerate() {
            let body = Text::of(200_000, i as u64 + 1);
            let id = home.write_file(&body).expect("write");
            let leaf = Leaf::Put {
                kind: Kind::File,
                id,
                size: 200_000,
            };
            root = home.change(&root, &["docs", name], leaf).expect("change");
        }
        (home, root)
    }
}

#[test]
fn opening_one_file_fetches_only_that_file() {
    let (home, root) = Trip::home_with_files();
    let mut standby = Boxes::hive(2);
    let path = vec!["docs".to_string(), "b.txt".to_string()];
    Trip::fetch(&home, &mut standby, root, Scope::Path(path));
    let entry = standby
        .lookup(&root, &["docs", "b.txt"])
        .expect("lookup")
        .expect("there");
    assert_eq!(
        standby.read_file(&entry.id()).expect("read"),
        Text::of(200_000, 2)
    );
    let other = home
        .lookup(&root, &["docs", "a.txt"])
        .expect("a")
        .expect("a");
    assert_eq!(standby.read_file(&other.id()), Err(Error::Missing));
    assert!(standby.store().bytes_in() < home.store().bytes_in() / 2);
}

#[test]
fn a_one_line_edit_moves_a_few_chunks() {
    let (mut home, root) = Trip::home_with_files();
    let mut standby = Boxes::hive(2);
    Trip::fetch(&home, &mut standby, root, Scope::Everything);
    let before = standby.store().bytes_in();
    let mut body = Text::of(200_000, 2);
    body[100_000..100_010].copy_from_slice(b"0123456789");
    let id = home.write_file(&body).expect("write");
    let new_root = home
        .change(
            &root,
            &["docs", "b.txt"],
            Leaf::Put {
                kind: Kind::File,
                id,
                size: 200_000,
            },
        )
        .expect("change");
    let objects = Trip::fetch(&home, &mut standby, new_root, Scope::Everything);
    let moved = standby.store().bytes_in() - before;
    assert!(objects <= 6, "{objects} objects moved");
    println!("ten-byte edit: {objects} objects, {moved} bytes");
    assert!(moved < 40_000, "{moved} bytes moved for a ten-byte edit");
}

#[test]
fn the_push_skips_what_a_complete_box_holds() {
    let (home, root) = Trip::home_with_files();
    let mut copy = Boxes::hive(2);
    Trip::fetch(&home, &mut copy, root, Scope::Everything);
    let none = home.missing_for(&root, Receiver::Complete, &|id| copy.store().has(id));
    assert_eq!(none, Ok(Vec::new()));
    let lazy = Boxes::hive(3);
    let all = home
        .missing_for(&root, Receiver::Partial, &|id| lazy.store().has(id))
        .expect("plan");
    assert_eq!(
        all.len(),
        copy.store().objects().len(),
        "everything the root reaches"
    );
}

#[test]
fn a_standby_holds_no_plaintext() {
    let (home, _) = Trip::home_with_files();
    let needle = &Text::of(200_000, 1)[..64];
    for sealed in home.store().objects().values() {
        assert!(!sealed.windows(needle.len()).any(|w| w == needle));
    }
}

#[test]
fn equal_heads_need_nothing_and_cost_little() {
    let (_, root) = Trip::home_with_files();
    let head = Head::new(root, losos_hivemind::VersionVector::first(1));
    assert_eq!(head.next_step(&head.clone()), Step::Nothing);
    assert!(head.encode().len() < 100);
    assert_eq!(Head::decode(&head.encode()), Ok(head.clone()));
    let later = head.advanced(ObjectId::new([1; 32]), 2);
    assert_eq!(head.next_step(&later), Step::Take);
}

#[test]
fn a_tampered_object_is_refused() {
    let (home, root) = Trip::home_with_files();
    let mut standby = Boxes::hive(2);
    let mut sealed = home.store().get(&root).expect("root");
    sealed[0] ^= 1;
    let walk = Walk::new(root, Scope::Everything);
    assert_eq!(
        walk.receive(&mut standby, root, sealed),
        Err(Error::Unsealed)
    );
}
