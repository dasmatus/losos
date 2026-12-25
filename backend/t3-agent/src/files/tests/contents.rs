//! What is in a file, its mode and its time.

use std::fs::{self, File, Permissions};
use std::os::unix::fs::{FileExt as _, MetadataExt as _, PermissionsExt as _};
use std::time::{Duration, SystemTime};

use super::pair::Pair;

#[tokio::test]
async fn a_file_arrives_as_it_is() {
    let mut pair = Pair::new();
    fs::write(pair.on_worker("run.sh"), "echo\n").unwrap();
    fs::set_permissions(pair.on_worker("run.sh"), Permissions::from_mode(0o755)).unwrap();
    pair.edge_catches_up();
    let (there, here) = (pair.on_worker("run.sh"), pair.on_edge("run.sh"));
    assert_eq!(fs::read(&here).unwrap(), b"echo\n");
    let (there, here) = (fs::metadata(there).unwrap(), fs::metadata(here).unwrap());
    assert_eq!(here.mode() & 0o777, 0o755);
    assert_eq!(
        (here.mtime(), here.mtime_nsec()),
        (there.mtime(), there.mtime_nsec())
    );
    assert!(pair.is_quiet());
}

#[tokio::test]
async fn only_the_mode_can_change() {
    let mut pair = Pair::new();
    fs::write(pair.on_edge("tool"), "x").unwrap();
    pair.worker_catches_up();
    fs::set_permissions(pair.on_edge("tool"), Permissions::from_mode(0o700)).unwrap();
    pair.worker_catches_up();
    let mode = fs::metadata(pair.on_worker("tool")).unwrap().mode();
    assert_eq!(mode & 0o777, 0o700);
    assert!(pair.is_quiet());
}

#[tokio::test]
async fn of_a_big_file_only_the_changed_block_goes() {
    let mut pair = Pair::new();
    let mut bytes: Vec<u8> = (0..3_000_000_u32).map(|at| at.to_le_bytes()[1]).collect();
    fs::write(pair.on_worker("big"), &bytes).unwrap();
    // A put, 46 blocks and the end.
    assert_eq!(pair.edge_catches_up(), 48);
    let file = File::options()
        .write(true)
        .open(pair.on_worker("big"))
        .unwrap();
    file.write_all_at(b"changed", 1_000_000).unwrap();
    bytes[1_000_000..1_000_007].copy_from_slice(b"changed");
    assert_eq!(pair.edge_catches_up(), 3);
    assert_eq!(fs::read(pair.on_edge("big")).unwrap(), bytes);
    // Shorter, and in the middle of a block.
    file.set_len(1_500_000).unwrap();
    pair.edge_catches_up();
    assert_eq!(fs::read(pair.on_edge("big")).unwrap(), bytes[..1_500_000]);
    assert!(pair.is_quiet());
}

#[tokio::test]
async fn a_wrong_old_file_is_sent_whole() {
    let mut pair = Pair::new();
    fs::write(pair.on_worker("big"), vec![1; 200_000]).unwrap();
    pair.edge_catches_up();
    // Damaged on the edge with its size and time kept: nobody can tell.
    let here = pair.on_edge("big");
    let time = fs::metadata(&here).unwrap().modified().unwrap();
    fs::write(&here, vec![2; 200_000]).unwrap();
    File::options()
        .write(true)
        .open(&here)
        .unwrap()
        .set_modified(time)
        .unwrap();
    let file = File::options()
        .write(true)
        .open(pair.on_worker("big"))
        .unwrap();
    file.write_all_at(&[3], 0).unwrap();
    // Older than what the edge has, which makes no difference.
    file.set_modified(time - Duration::from_secs(60)).unwrap();
    pair.edge_catches_up();
    assert_eq!(
        fs::read(&here).unwrap(),
        fs::read(pair.on_worker("big")).unwrap()
    );
}

#[tokio::test]
async fn a_change_within_the_same_moment_is_seen() {
    let mut pair = Pair::new();
    let path = pair.on_worker("quick");
    fs::write(&path, "one").unwrap();
    let time = SystemTime::now();
    let set = |time| {
        let file = File::options().write(true).open(&path).unwrap();
        file.set_modified(time).unwrap();
    };
    set(time);
    pair.edge_catches_up();
    fs::write(&path, "two").unwrap();
    set(time);
    pair.edge_catches_up();
    assert_eq!(fs::read(pair.on_edge("quick")).unwrap(), b"two");
}

#[tokio::test]
async fn a_file_that_changes_on_its_way_arrives_as_the_last_one() {
    let mut pair = Pair::new();
    let path = pair.on_worker("log");
    fs::write(&path, vec![b'a'; 200_000]).unwrap();
    let changed = Pair::path("work/log");
    let (_, sending) = pair.worker_mut().send(&changed, false).unwrap().unwrap();
    let old = SystemTime::now() - Duration::from_secs(5);
    fs::write(&path, vec![b'b'; 200_000]).unwrap();
    File::options()
        .write(true)
        .open(&path)
        .unwrap()
        .set_modified(old)
        .unwrap();
    let (mut puts, mut next) = (0, sending);
    while let Some(sending) = next {
        let (frame, rest) = sending.next(pair.worker_mut()).unwrap().unwrap();
        puts += usize::from(matches!(frame, losos_t3_core::Frame::Put(_)));
        if puts > 0 {
            Pair::take(pair.edge_mut(), frame);
        }
        next = rest;
    }
    assert_eq!(puts, 1);
    assert_eq!(fs::read(pair.on_edge("log")).unwrap(), vec![b'b'; 200_000]);
}
