use std::prelude::v1::*;

use super::Some as Test;
use crate::{GitIndex, Manifest, Reading, Stamp};

struct Folder;

impl Folder {
    fn of(entries: &[(&str, Stamp)]) -> Manifest {
        let mut manifest = Manifest::default();
        for (path, stamp) in entries {
            manifest.insert(Test::path(path), stamp.clone());
        }
        manifest
    }

    fn sent(edge: &Manifest, worker: &Manifest, shared: bool) -> Vec<std::string::String> {
        let paths = edge.compare(worker, shared).paths();
        paths.into_iter().map(|(path, _)| path.shown()).collect()
    }
}

#[test]
fn the_worker_is_made_like_the_edge() {
    let edge = Folder::of(&[
        ("/r/new", Test::file(1, 1)),
        ("/r/same", Test::file(1, 1)),
        ("/r/size", Test::file(1, 1)),
        ("/r/time", Test::file(1, 1)),
    ]);
    let worker = Folder::of(&[
        ("/r/extra", Test::folder()),
        ("/r/same", Test::file(1, 1)),
        ("/r/size", Test::file(2, 1)),
        ("/r/time", Test::file(1, 9)),
    ]);
    assert_eq!(
        Folder::sent(&edge, &worker, false),
        ["/r/new", "/r/size", "/r/time", "/r/extra"]
    );
    assert_eq!(Folder::sent(&edge, &edge, false).len(), 0);
}

#[test]
fn what_another_session_is_still_sending_stays() {
    let edge = Folder::of(&[("/r/a", Test::file(1, 5)), ("/r/b", Test::file(1, 5))]);
    let worker = Folder::of(&[
        ("/r/a", Test::file(1, 9)),
        ("/r/b", Test::file(1, 2)),
        ("/r/c", Test::file(1, 9)),
    ]);
    assert_eq!(Folder::sent(&edge, &worker, true), ["/r/b"]);
}

#[test]
fn a_digest_is_the_same_only_for_the_same_folder() {
    let one = Folder::of(&[("/r/a", Test::file(1, 5))]);
    let other = Folder::of(&[("/r/a", Test::file(1, 6))]);
    assert_eq!(one.digest(), one.clone().digest());
    assert_ne!(one.digest(), other.digest());
    assert_ne!(one.digest(), Manifest::default().digest());
}

#[test]
fn a_stamp_drops_what_would_lend_rights() {
    let stamp = Stamp::new(
        0o106_755,
        crate::Kind::File {
            size: 0,
            changed: 0,
        },
    );
    assert_eq!(stamp.mode(), 0o755);
}

#[test]
fn blocks_tell_what_changed() {
    let mut before = Reading::default();
    let first = before.block(b"one");
    before.block(b"two");
    assert_eq!(before.blocks(), 2);
    let before = before.end();
    let mut after = Reading::default();
    assert!(before.has(0, &after.block(b"one")));
    assert!(!before.has(1, &after.block(b"TWO")));
    assert!(!before.has(2, &first));
    assert_ne!(before.digest(), after.end().digest());
}

/// An index as git writes it, version 2 or 4.
struct Index(Vec<u8>);

impl Index {
    fn of(version: u32, paths: &[&str]) -> Self {
        let mut bytes = Vec::from(*b"DIRC");
        bytes.extend(version.to_be_bytes());
        bytes.extend(u32::try_from(paths.len()).expect("few").to_be_bytes());
        let mut last = "";
        for path in paths {
            bytes.extend([1; 60]);
            bytes.extend(u16::try_from(path.len()).expect("short").to_be_bytes());
            if version == 4 {
                let same = path
                    .bytes()
                    .zip(last.bytes())
                    .take_while(|(new, old)| new == old);
                let same = same.count();
                bytes.push(u8::try_from(last.len() - same).expect("short"));
                bytes.extend(path[same..].bytes());
                bytes.push(0);
            } else {
                bytes.extend(path.bytes());
                bytes.extend(std::vec![0; 8 - (62 + path.len()) % 8]);
            }
            last = path;
        }
        Self(bytes)
    }
}

#[test]
fn committed_folders_are_found_in_gits_index() {
    let paths = [
        "README",
        "action/node_modules/a/index.js",
        "action/node_modules/b",
        "src/target",
        "target/x",
    ];
    for version in [2, 4] {
        let index = GitIndex::read(&Index::of(version, &paths).0).expect("an index");
        let folders: Vec<_> = index.folders().collect();
        assert_eq!(
            folders,
            ["action/node_modules", "target"],
            "version {version}"
        );
    }
    assert!(GitIndex::read(b"DIRC").is_err());
    assert!(GitIndex::read(&Index::of(9, &paths).0).is_err());
}
