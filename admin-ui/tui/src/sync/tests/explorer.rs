//! The folder in Windows' File Explorer, on a real Windows.

use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use cloud_filter::placeholder::{Placeholder, UpdateOptions};

use super::pair::Pair;
use crate::sync::{Pass, Watch};

/// Try `done` for half a minute.
fn soon(what: &str, done: impl Fn() -> bool) {
    for _ in 0..300 {
        if done() {
            return;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    panic!("never {what}");
}

fn on_disk(at: &Path) -> Option<(bool, i64)> {
    let info = Placeholder::open(at).ok()?.info().ok()??;
    Some((info.is_in_sync(), info.on_disk_data_size()))
}

/// What **Free up space** does.
fn free(at: &Path) {
    let mut file = Placeholder::options()
        .exclusive()
        .write_access()
        .open(at)
        .unwrap();
    file.update(UpdateOptions::default().dehydrate(), None)
        .unwrap();
}

/// Ends the watching when the test is over, a failed one included: the scope
/// waits for it.
struct Ends<'a>(&'a AtomicBool);

impl Drop for Ends<'_> {
    fn drop(&mut self) {
        self.0.store(true, Ordering::SeqCst);
    }
}

#[test]
fn a_file_left_on_the_box_comes_back_when_it_is_opened() {
    let pair = Pair::beside(&std::env::current_dir().unwrap());
    pair.set("notes.txt", "from the box");
    pair.set("Plans/trip.txt", "tea and bread");
    let folder = pair.folder();
    folder.want(true).unwrap();
    let ends = AtomicBool::new(false);
    std::thread::scope(|scope| {
        let watching = scope.spawn(|| {
            Watch {
                pass: Pass {
                    folder: &folder,
                    credential: &pair.cloud.credential(),
                    pin: None,
                    device: "thinkpad",
                },
            }
            .run(|| !ends.load(Ordering::SeqCst), |_| {})
        });
        let _ends = Ends(&ends);
        let (notes, trip) = (pair.at("notes.txt"), pair.at("Plans/trip.txt"));
        soon("marked", || on_disk(&trip) == Some((true, 13)));
        soon("marked", || on_disk(&notes) == Some((true, 12)));
        free(&notes);
        free(&trip);
        assert_eq!(on_disk(&notes).unwrap().1, 0);
        assert_eq!(fs::read_to_string(&notes).unwrap(), "from the box");
        // Nothing was sent back or deleted for it.
        std::thread::sleep(Duration::from_secs(12));
        assert_eq!(
            pair.there("Plans/trip.txt").as_deref(),
            Some("tea and bread")
        );
        folder.want(false).unwrap();
        watching.join().unwrap().unwrap();
        // Off again: an ordinary folder with every file in it.
        assert!(on_disk(&trip).is_none());
        assert_eq!(
            pair.read("Plans/trip.txt").as_deref(),
            Some("tea and bread")
        );
    });
}
