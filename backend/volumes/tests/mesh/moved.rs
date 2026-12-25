//! Copies made by a build that kept them in SQLite's shrinking files.

mod old;
pub(crate) use old::Old;

use std::time::Duration;

use losos_volumes::block::Version;
use losos_volumes::message::{Holder, Reply, Request};
use losos_volumes::shelf::Shelf;

use crate::common::Mesh;

#[test]
fn an_older_builds_copy_is_moved_whole_and_kept() {
    let mesh = Mesh::empty(1);
    let file = Old::at(&mesh);
    let before = std::fs::read(&file).expect("the old file");
    let early = Old::find(&mesh);
    assert!(matches!(early, Reply::Refused { .. }), "{early:?}");
    assert_eq!(std::fs::read(&file).expect("untouched"), before);

    mesh.hosts()[0].shelf().move_old().expect("the shelf");
    let kept = mesh.folder().join("box0/1.before-turso");
    assert_eq!(std::fs::read(&kept).expect("kept"), before);
    let Reply::Found { state: Some(state) } = Old::find(&mesh) else {
        panic!("no copy");
    };
    assert_eq!(state.version(), Version::new(9));
    mesh.hosts()[0].shelf().move_old().expect("the shelf");
    let copy = mesh.folder().join("copy");
    for tail in ["", "-wal"] {
        let from = format!("{}{tail}", file.display());
        std::fs::copy(from, format!("{}{tail}", copy.display())).expect("a look");
    }
    Old::is_whole(&mesh, &copy);
}

/// The power goes at each step of the move. No box hears that there is no
/// copy, and the next start finishes it.
#[test]
fn a_move_cut_short_is_done_again() {
    for step in 0..6 {
        let mesh = Mesh::empty(1);
        let file = Old::at(&mesh);
        let root = mesh.folder().join("box0");
        let link = |from: &str, to: &str| {
            std::fs::hard_link(root.join(from), root.join(to)).expect("a second name");
        };
        let gone = |name: &str| std::fs::remove_file(root.join(name)).expect(name);
        std::fs::write(root.join("db.moved"), "half a file").expect("half");
        std::fs::write(root.join("db.moved-wal"), "half a log").expect("half");
        link("db.volume-wal", "1.before-turso-wal");
        if step > 0 {
            link("db.volume", "1.before-turso");
        }
        if step > 1 {
            std::fs::write(root.join("db.moving"), "1").expect("the note");
        }
        if step > 2 {
            gone("db.volume");
        }
        if step > 3 {
            gone("db.volume-wal");
        }
        if step > 4 {
            mesh.hosts()[0].shelf().move_old().expect("the shelf");
            std::fs::write(root.join("db.moving"), "1").expect("the note again");
        }
        let early = Old::find(&mesh);
        assert!(matches!(early, Reply::Refused { .. }), "{step}: {early:?}");
        let make = Request::Create {
            record: mesh.record().clone(),
        };
        let new = mesh.hosts()[0]
            .shelf()
            .answer("box0", make.into())
            .into_head();
        assert!(matches!(new, Reply::Refused { .. }), "{step}: {new:?}");
        mesh.hosts()[0].shelf().move_old().expect("the shelf");
        Old::is_whole(&mesh, &file);
        assert!(!root.join("db.moving").exists() && !root.join("db.moved").exists());
    }
}

/// One that finds no space, say, can still be deleted, all of it.
#[test]
fn a_copy_not_moved_yet_is_deleted_whole() {
    for (note, file) in [(false, true), (true, true), (true, false)] {
        let mesh = Mesh::empty(1);
        let old = Old::at(&mesh);
        let root = mesh.folder().join("box0");
        std::fs::hard_link(&old, root.join("1.before-turso")).expect("a second name");
        let _ = std::fs::copy(root.join("db.volume-wal"), root.join("1.before-turso-wal"));
        if note {
            std::fs::write(root.join("db.moving"), "1").expect("the note");
        }
        if !file {
            std::fs::remove_file(&old).expect("the file");
            std::fs::remove_file(root.join("db.volume-wal")).expect("its log");
        }
        let lease = Duration::from_millis(300);
        let shelf = Shelf::new(root.clone(), lease);
        let listed = shelf.answer("box0", Request::List.into()).into_head();
        let records = vec![mesh.record().clone()];
        assert_eq!(listed, Reply::Volumes { records });
        let volume = Holder::build()
            .name(mesh.record().name().clone())
            .id(mesh.record().id().clone())
            .writer("box0".into())
            .epoch(0)
            .done();
        let remove = || Request::Remove {
            volume: volume.clone(),
        };
        let early = shelf.answer("box0", remove().into()).into_head();
        assert!(matches!(early, Reply::Refused { .. }), "{early:?}");
        std::thread::sleep(lease);
        let gone = shelf.answer("box0", remove().into()).into_head();
        assert!(matches!(gone, Reply::Done { .. }), "{gone:?}");
        shelf.move_old().expect("the shelf");
        let left = std::fs::read_dir(&root).expect("the shelf");
        let left: Vec<_> = left.map(|file| file.expect("a file").file_name()).collect();
        assert_eq!(left, ["1.deleted"]);
    }
}
