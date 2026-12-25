use super::*;
use crate::cloud::{Changed, Config};
use std::fs;
use std::time::Duration;
use tokio::sync::broadcast::{error::TryRecvError, Receiver};

fn cloud() -> (assert_fs::TempDir, Arc<Cloud>) {
    let dir = assert_fs::TempDir::new().unwrap();
    let cloud = Arc::new(Cloud::open(dir.path(), Config::default()).unwrap());
    cloud.store.ensure_home("matus").unwrap();
    (dir, cloud)
}

/// Wait until `check` holds, for at most ten seconds.
fn eventually(mut check: impl FnMut() -> bool) -> bool {
    let end = Instant::now() + Duration::from_secs(10);
    while Instant::now() < end {
        if check() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    false
}

/// Wait up to five seconds for the next change, panicking if none comes.
fn next_change(changes: &mut Receiver<Changed>) -> Changed {
    let end = Instant::now() + Duration::from_secs(5);
    loop {
        match changes.try_recv() {
            Ok(event) => return event,
            Err(TryRecvError::Empty) if Instant::now() < end => {
                std::thread::sleep(Duration::from_millis(20));
            }
            Err(TryRecvError::Empty) => panic!("no change was heard within five seconds"),
            Err(TryRecvError::Lagged(skipped)) => {
                panic!("the changes channel lagged by {skipped} events");
            }
            Err(TryRecvError::Closed) => panic!("the changes channel closed"),
        }
    }
}

#[test]
fn files_written_behind_the_stores_back_get_rows_and_etags() {
    let (dir, cloud) = cloud();
    let root_etag = cloud.store.stat("matus", "").unwrap().into_etag();
    spawn(cloud.clone()).unwrap();
    let files = dir.path().join("matus/files");

    // A new folder with a file in it, the way a Windows copy makes them.
    fs::create_dir(files.join("Trip")).unwrap();
    fs::create_dir(files.join("Trip/Day 1")).unwrap();
    fs::write(files.join("Trip/Day 1/notes.txt"), b"hello").unwrap();
    assert!(eventually(|| cloud
        .store
        .stat("matus", "Trip/Day 1/notes.txt")
        .is_ok_and(|e| e.size() == 5)));
    assert_ne!(*cloud.store.stat("matus", "").unwrap().etag(), root_etag);

    // Rewritten in place: a new ETag, and the listeners hear of it.
    let mut changes = cloud.subscribe();
    let before = cloud.store.stat("matus", "Trip/Day 1/notes.txt").unwrap();
    std::thread::sleep(Duration::from_millis(1100));
    fs::write(files.join("Trip/Day 1/notes.txt"), b"hello, again").unwrap();
    assert!(eventually(|| cloud
        .store
        .stat("matus", "Trip/Day 1/notes.txt")
        .is_ok_and(|e| e.size() == 12 && *e.etag() != *before.etag())));
    let heard = next_change(&mut changes);
    assert_eq!(
        (heard.owner.as_str(), heard.file_id),
        ("matus", before.id())
    );

    // Renamed keeps nothing behind; deleted is gone from the table.
    fs::rename(files.join("Trip/Day 1"), files.join("Trip/First day")).unwrap();
    assert!(eventually(|| cloud
        .store
        .stat("matus", "Trip/First day/notes.txt")
        .is_ok()
        && cloud.store.stat("matus", "Trip/Day 1").is_err()));
    fs::remove_file(files.join("Trip/First day/notes.txt")).unwrap();
    assert!(eventually(|| cloud
        .store
        .stat("matus", "Trip/First day/notes.txt")
        .is_err()));
}

#[test]
fn a_new_home_is_watched_too() {
    let (dir, cloud) = cloud();
    spawn(cloud.clone()).unwrap();
    fs::create_dir_all(dir.path().join("eva/files/Docs")).unwrap();
    // The folders appear in one go; give the watch on `eva/` a moment
    // before writing below it.
    std::thread::sleep(Duration::from_millis(200));
    fs::write(dir.path().join("eva/files/Docs/a.txt"), b"a").unwrap();
    assert!(eventually(|| cloud.store.stat("eva", "Docs/a.txt").is_ok()));
}
