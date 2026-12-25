//! A peer's tree cannot write outside the working copy: names like `..`,
//! `a/b`, `.git` or a name given twice (a symlink and a folder) refuse at
//! decode, and `.speedrun` refuses at checkout. The pull fails, and
//! nothing lands beside the worktree or in speedrun's own folder.

use crate::common::*;
use speedrun_core::hash::ObjectId;
use speedrun_core::object::{Commit, Mode, Object, TreeEntry};
use std::fs;
use std::path::Path;
use tear_pbt::prelude::*;

/// Writing hand-made objects into a bare remote.
trait HostileRemote {
    /// Store `object` as its encoded bytes and return its id.
    fn put_object(&self, object: &Object) -> ObjectId;

    /// A commit on top of `main` whose tree is hostile in way `kind`.
    fn push_hostile_tree(&self, kind: u8);
}

impl HostileRemote for Path {
    fn put_object(&self, object: &Object) -> ObjectId {
        let id = object.id();
        let hex = id.to_hex();
        let dir = self.join("objects").join(&hex[..2]);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join(&hex[2..]), object.encode()).unwrap();
        id
    }

    fn push_hostile_tree(&self, kind: u8) {
        let chunk = self.put_object(&Object::Chunk(b"escaped\n".to_vec()));
        let blob = self.put_object(&Object::Blob(vec![chunk]));
        let link = self.put_object(&Object::Chunk(b"../outside".to_vec()));
        let link = self.put_object(&Object::Blob(vec![link]));
        let entry = |name: &str, mode, id| {
            TreeEntry::build()
                .name(name.to_string())
                .mode(mode)
                .id(id)
                .done()
        };
        let inner = self.put_object(&Object::Tree(vec![entry("escaped", Mode::File, blob)]));
        let entries = match kind {
            0 => vec![entry("..", Mode::Dir, inner)],
            1 => vec![entry("../escaped", Mode::File, blob)],
            2 => vec![
                entry("d", Mode::Symlink, link),
                entry("d", Mode::Dir, inner),
            ],
            3 => vec![entry(".GIT", Mode::Dir, inner)],
            _ => vec![entry(".speedrun", Mode::Dir, inner)],
        };
        let tree = self.put_object(&Object::Tree(entries));
        let head = self.join("refs/workspaces/main");
        let parent = fs::read_to_string(&head).unwrap();
        let parent = ObjectId::from_hex(parent.trim()).unwrap();
        let commit = self.put_object(&Object::Commit(
            Commit::build()
                .tree(tree)
                .parents(vec![parent])
                .message("hostile".to_string())
                .author("peer".to_string())
                .time(1)
                .git(None)
                .done(),
        ));
        fs::write(head, format!("{}\n", commit.to_hex())).unwrap();
    }
}

#[tear_pbt::test(runs = 10)]
fn a_hostile_tree_never_writes_outside_the_worktree() {
    property(gens::u8_range(0..=4), |_cx, kind| {
        let dir = TempDir::new("hostile");
        let (a, b, bare) = (
            dir.value().join("a"),
            dir.value().join("b"),
            dir.value().join("bare"),
        );
        fs::create_dir_all(&a).unwrap();
        fs::create_dir_all(dir.value().join("outside")).unwrap();
        ok(&a, &["init"]);
        write(&a.join("f"), "one\n");
        ok(&a, &["sync", "push", s(&bare)]);
        ok(&a, &["clone", s(&bare), s(&b)]);
        bare.push_hostile_tree(kind);
        let pulled = run(&b, &["sync", "pull", s(&bare)]);
        prop_assert!(!pulled.status.success(), "a hostile tree {kind} was pulled");
        prop_assert!(!dir.value().join("escaped").exists());
        prop_assert!(!dir.value().join("outside/escaped").exists());
        prop_assert!(!b.join(".GIT").exists() && !b.join(".git").exists());
        prop_assert!(!b.join(".speedrun/escaped").exists());
        prop_assert_eq!(read(&b.join("f")), "one\n");
    })
    .total_generation_timeout_ms(Some(Budget::millis()))
    .check();
}
