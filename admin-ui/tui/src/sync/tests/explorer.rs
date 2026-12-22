//! The folder in Windows' File Explorer, on a real Windows.

use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use cloud_filter::placeholder::UpdateOptions;

use super::pair::Pair;
use crate::sync::explorer::Explorer;
use crate::sync::{Pass, Watch};

type Seen = Result<Option<(bool, i64)>, String>;

/// Whether Windows has `at` marked as the same on the box, and how much of
/// it is on the disk.
fn on_disk(at: &Path) -> Seen {
    let info = Explorer::opened(at, true)
        .map_err(|error| error.to_string())?
        .info()
        .map_err(|error| error.to_string())?;
    Ok(info.map(|info| (info.is_in_sync(), info.on_disk_data_size())))
}

/// Wait half a minute for `at` to be marked with all of it here.
fn marked(at: &Path, size: i64) {
    let mut seen = on_disk(at);
    for _ in 0..300 {
        if seen == Ok(Some((true, size))) {
            return;
        }
        std::thread::sleep(Duration::from_millis(100));
        seen = on_disk(at);
    }
    let root = at.ancestors().find(|at| at.ends_with("LosOS")).unwrap();
    for entry in fs::read_dir(root).unwrap() {
        eprintln!("there: {entry:?}");
    }
    eprintln!("record: {:?}", walk(root.parent().unwrap()));
    panic!("{} is {seen:?}", at.display());
}

fn walk(at: &Path) -> Vec<String> {
    let mut all = Vec::new();
    for entry in fs::read_dir(at).unwrap().flatten() {
        let path = entry.path();
        all.push(path.display().to_string());
        if path.is_dir() { all.extend(walk(&path)); }
        else if path.to_string_lossy().contains("sync") { all.push(fs::read_to_string(&path).unwrap_or_default()); }
    }
    all
}

/// What **Free up space** does.
fn free(at: &Path) {
    let mut file = Explorer::opened(at, false).unwrap();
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
    let _ = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::DEBUG)
        .with_test_writer()
        .without_time()
        .try_init();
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
            .run(|| !ends.load(Ordering::SeqCst), |status| tracing::debug!(?status, "now"))
            .inspect_err(|error| tracing::debug!(?error, "ended"))
        });
        let _ends = Ends(&ends);
        let (notes, trip) = (pair.at("notes.txt"), pair.at("Plans/trip.txt"));
        marked(&trip, 13);
        marked(&notes, 12);
        free(&notes);
        free(&trip);
        assert_eq!(on_disk(&notes), Ok(Some((true, 0))));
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
        assert_eq!(on_disk(&trip), Ok(None));
        assert_eq!(
            pair.read("Plans/trip.txt").as_deref(),
            Some("tea and bread")
        );
    });
}
