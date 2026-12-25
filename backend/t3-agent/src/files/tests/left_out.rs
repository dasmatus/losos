//! What is not kept in step, the start of a session, and lost events.

use std::fs;
use std::os::unix::net::UnixListener;

use super::pair::Pair;

#[tokio::test]
async fn at_the_start_the_edge_counts() {
    let mut pair = Pair::with(|edge, worker| {
        fs::write(edge.join("both"), "edge").unwrap();
        fs::write(worker.join("both"), "of an earlier session").unwrap();
        fs::write(worker.join("left"), "of an earlier session").unwrap();
        fs::create_dir(worker.join("node_modules")).unwrap();
        fs::write(worker.join("node_modules/kept"), "1").unwrap();
    });
    assert_eq!(fs::read(pair.on_worker("both")).unwrap(), b"edge");
    assert!(!pair.on_worker("left").exists());
    assert!(pair.on_worker("node_modules/kept").exists());
    assert!(!pair.on_edge("node_modules").exists());
    assert!(pair.is_quiet());
}

#[tokio::test]
async fn caches_and_sockets_stay_where_they_are() {
    let mut pair = Pair::new();
    for name in ["node_modules", "target", ".venv", "cache", ".git"] {
        fs::create_dir(pair.on_worker(name)).unwrap();
        fs::write(pair.on_worker(name).join("file"), "1").unwrap();
    }
    fs::write(pair.on_worker("cache/CACHEDIR.TAG"), "Signature").unwrap();
    fs::write(pair.on_worker(".git/index.lock"), "1").unwrap();
    let _socket = UnixListener::bind(pair.on_worker("socket")).unwrap();
    pair.edge_catches_up();
    for name in ["node_modules", "target", ".venv", "cache", "socket"] {
        assert!(!pair.on_edge(name).exists(), "{name}");
    }
    assert!(pair.on_edge(".git/file").exists());
    assert!(!pair.on_edge(".git/index.lock").exists());
    fs::write(pair.on_worker("cache/more"), "1").unwrap();
    assert!(pair.is_quiet());
}

#[tokio::test]
async fn an_index_that_git_rewrites_arrives_whole() {
    let mut pair = Pair::new();
    fs::create_dir_all(pair.on_worker(".git/refs/heads")).unwrap();
    for round in 0..20_u32 {
        let index = vec![round.to_le_bytes()[0]; 90_000 + round as usize];
        fs::write(pair.on_worker(".git/index.lock"), &index).unwrap();
        fs::rename(
            pair.on_worker(".git/index.lock"),
            pair.on_worker(".git/index"),
        )
        .unwrap();
        pair.edge_catches_up();
        assert_eq!(fs::read(pair.on_edge(".git/index")).unwrap(), index);
    }
    assert!(!pair.on_edge(".git/index.lock").exists());
}

#[tokio::test]
async fn a_second_look_finds_what_the_kernel_did_not_tell() {
    let mut pair = Pair::new();
    fs::create_dir(pair.on_worker("folder")).unwrap();
    fs::write(pair.on_worker("folder/gone"), "1").unwrap();
    pair.edge_catches_up();
    fs::write(pair.on_worker("folder/new"), "1").unwrap();
    fs::remove_file(pair.on_worker("folder/gone")).unwrap();
    for path in pair.worker.rescan().unwrap() {
        Pair::send(&mut pair.worker, &mut pair.edge, &path, false);
    }
    assert!(pair.on_edge("folder/new").exists());
    assert!(!pair.on_edge("folder/gone").exists());
    // The new watches work.
    fs::write(pair.on_worker("folder/new"), "22").unwrap();
    pair.edge_catches_up();
    assert_eq!(fs::read(pair.on_edge("folder/new")).unwrap(), b"22");
}

/// More events than the kernel keeps: 16384 by default.
#[tokio::test]
async fn an_overflowing_queue_loses_nothing() {
    let mut pair = Pair::new();
    let most = fs::read_to_string("/proc/sys/fs/inotify/max_queued_events").unwrap();
    let most: usize = most.trim().parse().unwrap();
    if most > 100_000 {
        eprintln!("this kernel keeps {most} events: too many to overflow");
        return;
    }
    for round in 0..=most / 40 {
        for name in 0..20 {
            // Two names in turn, or the kernel makes one event of two.
            fs::write(pair.on_worker(&name.to_string()), round.to_string()).unwrap();
        }
    }
    fs::write(pair.on_worker("last"), "behind the overflow").unwrap();
    pair.edge_catches_up();
    let last = (most / 40).to_string();
    for name in 0..20 {
        let here = fs::read_to_string(pair.on_edge(&name.to_string())).unwrap();
        assert_eq!(here, last);
    }
    assert!(pair.on_edge("last").exists());
    assert!(pair.is_quiet());
}
