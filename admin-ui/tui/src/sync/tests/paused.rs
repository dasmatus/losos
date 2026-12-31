//! Pausing from another program, as the app's tray does.

use std::time::Duration;

use super::pair::Pair;
use crate::sync::{Stage, Status};

#[test]
fn a_paused_folder_waits_and_goes_on() {
    let pair = Pair::new();
    let folder = pair.folder();
    folder.want(true).unwrap();
    folder.pause(true).unwrap();
    pair.set("later.md", "from the box");
    let mut seen = Vec::new();
    std::thread::scope(|threads| {
        threads.spawn(|| {
            std::thread::sleep(Duration::from_millis(600));
            assert_eq!(pair.read("later.md"), None);
            assert_eq!(Status::load(folder.state()).stage(), Stage::Paused);
            folder.pause(false).unwrap();
        });
        pair.watch(|status| {
            seen.push(status.stage());
            if status.stage() == Stage::Synced {
                folder.want(false).unwrap();
            }
        });
    });
    assert_eq!(seen.first(), Some(&Stage::Paused));
    assert_eq!(seen.last(), Some(&Stage::Synced));
    assert_eq!(pair.read("later.md").unwrap(), "from the box");
}

#[test]
fn a_pass_paused_halfway_loses_nothing() {
    let pair = Pair::new();
    for name in ["one", "two", "three"] {
        pair.set(name, name);
    }
    let paused = pair.sync_seeing(|status| {
        if status.done() == 1 {
            pair.folder().pause(true).unwrap();
        }
    });
    assert_eq!(paused.unwrap_err().code(), "losos::sync::paused");
    pair.folder().pause(false).unwrap();
    pair.sync().unwrap();
    for name in ["one", "two", "three"] {
        assert_eq!(pair.read(name).unwrap(), name);
    }
}

#[test]
fn turned_on_again_it_is_not_paused() {
    let pair = Pair::new();
    let folder = pair.folder();
    folder.want(true).unwrap();
    folder.pause(true).unwrap();
    folder.want(false).unwrap();
    folder.want(true).unwrap();
    assert!(!folder.paused());
}
