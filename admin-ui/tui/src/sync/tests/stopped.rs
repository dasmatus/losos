//! Passes that stop before they are through, and files that never rest.

use std::fs;
use std::panic::AssertUnwindSafe;

use super::pair::Pair;
use crate::sync::{Pass, Status};

#[test]
fn a_first_pass_that_is_killed_leaves_nothing_out() {
    let pair = Pair::new();
    let names: Vec<String> = (0..80).map(|at| format!("{at:02}.txt")).collect();
    for name in &names {
        pair.set(name, "one");
    }
    let killed = std::panic::catch_unwind(AssertUnwindSafe(|| {
        let folder = pair.folder();
        let credential = pair.cloud().credential();
        let pass = Pass::build()
            .folder(&folder)
            .credential(&credential)
            .pin(None)
            .device("thinkpad")
            .done();
        pass.settle(|status: &Status| assert!(status.done() <= 50, "the power is out"))
    }));
    assert!(killed.is_err() && pair.read("51.txt").is_none());
    // It was killed while this one came down, after the record was saved.
    fs::remove_file(pair.at("50.txt")).unwrap();
    pair.sync().unwrap();
    for name in &names {
        assert_eq!(pair.read(name).as_deref(), Some("one"), "{name}");
    }
}

#[test]
fn a_box_that_goes_away_leaves_no_folder_half_done() {
    let pair = Pair::new();
    for name in ["work", "work-old"] {
        pair.cloud().shelf().put(name, Ok(None));
        pair.set(&format!("{name}/a.txt"), "one");
    }
    pair.sync().unwrap();
    pair.sync().unwrap();
    // `work-old` comes before what is in `work`, and there it ends.
    pair.set("work/b.txt", "two");
    pair.cloud().shelf().put("work/a.txt", Err(()));
    pair.set("work-old/b.txt", "two");
    pair.cloud()
        .shelf()
        .set_breaks(Some("work-old/b.txt".into()));
    pair.sync().unwrap_err();
    pair.cloud().shelf().set_breaks(None);
    pair.sync().unwrap();
    assert_eq!(pair.read("work/b.txt").as_deref(), Some("two"));
    assert_eq!(pair.read("work-old/b.txt").as_deref(), Some("two"));
    assert_eq!(pair.read("work/a.txt"), None);
}

#[test]
fn a_file_that_never_rests_is_named_and_not_called_synced() {
    let pair = Pair::new();
    pair.set("a.txt", "0");
    pair.set("log.txt", "0");
    let mut last = Status::default();
    let mut lines = 0;
    let report = Pass::build()
        .folder(&pair.folder())
        .credential(&pair.cloud().credential())
        .pin(None)
        .device("thinkpad")
        .done()
        .settle(|status| {
            last = status.clone();
            // Once `a.txt` is here, `log.txt` is another one than was listed.
            lines += 1;
            pair.set("a.txt", &lines.to_string());
            pair.set("log.txt", &format!("line {lines}"));
        })
        .unwrap();
    assert_eq!(*report.again(), ["log.txt"]);
    assert_eq!(last.skipped().len(), 1, "{last:?}");
    assert!(last.skipped()[0].starts_with("log.txt: "), "{last:?}");
}

#[test]
fn a_second_copy_in_the_same_minute_gets_a_number() {
    let pair = Pair::new();
    pair.set("plan.md", "one");
    pair.sync().unwrap();
    for round in ["first", "second", "third"] {
        pair.write("plan.md", &format!("mine, {round}"));
        pair.set("plan.md", &format!("theirs, {round}"));
        assert!(pair.sync().unwrap().again().is_empty(), "{round}");
    }
    let mut mine: Vec<String> = pair
        .copies("plan")
        .iter()
        .map(|name| fs::read_to_string(pair.at(name)).unwrap())
        .collect();
    mine.sort();
    assert_eq!(mine, ["mine, first", "mine, second", "mine, third"]);
}
