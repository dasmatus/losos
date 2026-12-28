//! Both sides changed the same path before either heard of the other.

use std::fs::{self, File};
use std::path::Path;
use std::time::{Duration, SystemTime};

use losos_t3_core::FilePath;

use super::pair::Pair;
use crate::files::{Sending, Sync, Todo};

fn write(path: &Path, text: &str, seconds: u64) {
    fs::write(path, text).unwrap();
    let time = SystemTime::UNIX_EPOCH + Duration::from_secs(1_800_000_000 + seconds);
    let file = File::options().write(true).open(path).unwrap();
    file.set_modified(time).unwrap();
}

/// Every frame of one path, made before the other side is heard.
fn frames(from: &mut Sync, path: &FilePath) -> Vec<losos_t3_core::Frame> {
    let mut frames = Vec::new();
    let mut next = from.send(path, false).unwrap();
    while let Some((frame, rest)) = next {
        frames.push(frame);
        next = rest.and_then(|rest: Sending| rest.next(from).unwrap());
    }
    frames
}

/// Both send at the same time, and then each takes what the other sent.
fn cross(pair: &mut Pair, name: &str) {
    let path = Pair::path(name);
    let from_edge = frames(pair.edge_mut(), &path);
    let from_worker = frames(pair.worker_mut(), &path);
    for frame in from_edge {
        assert_eq!(Pair::take(pair.worker_mut(), frame), Todo::Nothing);
    }
    for frame in from_worker {
        assert_eq!(Pair::take(pair.edge_mut(), frame), Todo::Nothing);
    }
}

#[tokio::test]
async fn the_newer_file_wins_on_both_sides() {
    for (edge, worker, winner) in [(1, 2, "worker"), (2, 1, "edge"), (3, 3, "edge")] {
        let mut pair = Pair::new();
        write(&pair.on_edge("file"), "base", 0);
        pair.worker_catches_up();
        write(&pair.on_edge("file"), "edge", edge);
        write(&pair.on_worker("file"), "worker", worker);
        cross(&mut pair, "work/file");
        assert_eq!(fs::read_to_string(pair.on_edge("file")).unwrap(), winner);
        assert_eq!(fs::read_to_string(pair.on_worker("file")).unwrap(), winner);
        assert!(pair.is_quiet());
    }
}

#[tokio::test]
async fn a_file_wins_over_its_deletion() {
    let mut pair = Pair::new();
    write(&pair.on_edge("file"), "base", 0);
    pair.worker_catches_up();
    fs::remove_file(pair.on_edge("file")).unwrap();
    write(&pair.on_worker("file"), "kept", 1);
    cross(&mut pair, "work/file");
    assert_eq!(fs::read_to_string(pair.on_edge("file")).unwrap(), "kept");
    assert_eq!(fs::read_to_string(pair.on_worker("file")).unwrap(), "kept");
}

#[tokio::test]
async fn a_change_nobody_told_yet_is_not_lost() {
    let mut pair = Pair::new();
    write(&pair.on_edge("file"), "base", 0);
    pair.worker_catches_up();
    write(&pair.on_edge("file"), "old", 1);
    write(&pair.on_worker("file"), "newer", 2);
    // The worker has not looked yet when the edge's change comes in.
    pair.worker_catches_up();
    assert_eq!(fs::read_to_string(pair.on_edge("file")).unwrap(), "newer");
    assert_eq!(fs::read_to_string(pair.on_worker("file")).unwrap(), "newer");
    assert!(pair.is_quiet());
}

#[tokio::test]
async fn a_folder_stays_while_something_new_is_in_it() {
    let mut pair = Pair::new();
    fs::create_dir(pair.on_edge("folder")).unwrap();
    write(&pair.on_edge("folder/old"), "1", 0);
    pair.worker_catches_up();
    fs::remove_dir_all(pair.on_edge("folder")).unwrap();
    write(&pair.on_worker("folder/new"), "2", 1);
    pair.worker_catches_up();
    pair.edge_catches_up();
    assert_eq!(fs::read_to_string(pair.on_edge("folder/new")).unwrap(), "2");
    assert!(!pair.on_worker("folder/old").exists());
    assert!(pair.is_quiet());
}
