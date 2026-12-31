//! Whole passes between a folder on the disk and a small cloud.

mod cloud;
#[cfg(windows)]
mod explorer;
mod nested;
mod owner;
mod pair;
mod paused;
#[cfg(not(target_arch = "wasm32"))]
mod restart;
mod shelf;
mod stopped;

use std::fs;

use super::*;
use pair::Pair;

#[test]
fn both_sides_end_up_the_same_and_a_quiet_pass_asks_once() {
    let pair = Pair::new();
    pair.cloud().shelf().put("Trip plans", Ok(None));
    pair.set("Trip plans/a b.txt", "from the box");
    pair.write("Work/deep/notes.md", "from here");
    let report = pair.sync().unwrap();
    assert!(
        report.again().is_empty() && report.skipped().is_empty(),
        "{report:?}"
    );
    assert_eq!(pair.read("Trip plans/a b.txt").unwrap(), "from the box");
    assert_eq!(pair.there("Work/deep/notes.md").unwrap(), "from here");
    pair.sync().unwrap();
    let before = pair.cloud().shelf().calls().len();
    assert_eq!(pair.sync().unwrap(), Report::default());
    assert_eq!(pair.cloud().shelf().calls()[before..], ["PROPFIND "]);
}

#[test]
fn changes_and_deletions_cross_over() {
    let pair = Pair::new();
    for name in ["edit-here", "edit-there", "drop-here", "drop-there"] {
        pair.set(name, "one");
    }
    pair.sync().unwrap();
    pair.write("edit-here", "two from here");
    pair.set("edit-there", "two from the box");
    fs::remove_file(pair.at("drop-here")).unwrap();
    pair.cloud().shelf().put("drop-there", Err(()));
    pair.sync().unwrap();
    assert_eq!(pair.there("edit-here").unwrap(), "two from here");
    assert_eq!(pair.read("edit-there").unwrap(), "two from the box");
    assert_eq!(pair.there("drop-here"), None);
    assert_eq!(pair.read("drop-there"), None);
}

#[test]
fn a_file_changed_on_both_sides_is_kept_twice() {
    let pair = Pair::new();
    pair.set("plan.md", "one");
    pair.sync().unwrap();
    pair.write("plan.md", "mine, longer");
    pair.set("plan.md", "theirs");
    pair.sync().unwrap();
    assert_eq!(pair.read("plan.md").unwrap(), "theirs");
    let copies = pair.copies("plan");
    assert_eq!(copies.len(), 1, "{copies:?}");
    assert_eq!(pair.read(&copies[0]).unwrap(), "mine, longer");
    assert_eq!(pair.there(&copies[0]).unwrap(), "mine, longer");
}

#[test]
fn an_edit_wins_over_a_deletion() {
    let pair = Pair::new();
    pair.set("kept-here", "one");
    pair.set("kept-there", "one");
    pair.sync().unwrap();
    pair.write("kept-here", "edited");
    pair.cloud().shelf().put("kept-here", Err(()));
    fs::remove_file(pair.at("kept-there")).unwrap();
    pair.set("kept-there", "edited");
    pair.sync().unwrap();
    assert_eq!(pair.there("kept-here").unwrap(), "edited");
    assert_eq!(pair.read("kept-there").unwrap(), "edited");
}

#[test]
fn a_folder_goes_with_what_was_in_it_and_stays_for_what_is_new() {
    let pair = Pair::new();
    for name in ["gone", "stays"] {
        pair.cloud().shelf().put(name, Ok(None));
        pair.set(&format!("{name}/a.txt"), "one");
    }
    pair.sync().unwrap();
    fs::remove_dir_all(pair.at("gone")).unwrap();
    pair.write("stays/new.txt", "new");
    pair.cloud().shelf().put("stays", Err(()));
    pair.sync().unwrap();
    assert!(!pair.cloud().shelf().held().contains_key("gone"));
    assert_eq!(pair.there("stays/new.txt").unwrap(), "new");
    assert_eq!(pair.read("stays/a.txt"), None);
}

#[test]
fn a_missing_folder_or_another_cloud_deletes_nothing() {
    let pair = Pair::new();
    pair.set("a.txt", "one");
    pair.write("b.txt", "two");
    pair.sync().unwrap();
    // The drive is not plugged in.
    fs::rename(pair.at(""), pair.dir().path().join("away")).unwrap();
    assert_eq!(pair.sync().unwrap_err().code(), "losos::sync::gone");
    fs::create_dir(pair.at("")).unwrap();
    assert_eq!(pair.sync().unwrap_err().code(), "losos::sync::gone");
    assert_eq!(pair.there("a.txt").unwrap(), "one");
    fs::remove_dir(pair.at("")).unwrap();
    fs::rename(pair.dir().path().join("away"), pair.at("")).unwrap();
    // The box was set up again and is empty.
    {
        let mut shelf = pair.cloud().shelf();
        shelf.held_mut().clear();
        shelf.set_id("cloud-b".into());
    }
    pair.sync().unwrap();
    assert_eq!(pair.there("a.txt").unwrap(), "one");
    assert_eq!(pair.there("b.txt").unwrap(), "two");
}

#[test]
fn a_first_pass_over_the_same_files_sends_none_again() {
    let pair = Pair::new();
    pair.set("same.txt", "same");
    pair.set("other.txt", "theirs");
    pair.write("same.txt", "same");
    pair.write("other.txt", "mine!!");
    pair.sync().unwrap();
    assert!(!pair
        .cloud()
        .shelf()
        .calls()
        .contains(&"PUT same.txt".to_string()));
    assert_eq!(pair.read("other.txt").unwrap(), "theirs");
    assert_eq!(pair.copies("other").len(), 1);
}

#[test]
fn a_revoked_password_says_so_and_changes_nothing() {
    let pair = Pair::new();
    pair.set("a.txt", "one");
    pair.sync().unwrap();
    pair.cloud().shelf().set_password("another".into());
    assert_eq!(pair.sync().unwrap_err().code(), "losos::sync::password");
    assert_eq!(pair.read("a.txt").unwrap(), "one");
}

#[cfg(unix)]
#[test]
fn a_link_is_left_alone() {
    let pair = Pair::new();
    pair.write("a.txt", "one");
    std::os::unix::fs::symlink("/etc", pair.at("link")).unwrap();
    pair.sync().unwrap();
    pair.sync().unwrap();
    assert!(pair.at("link").is_symlink());
    assert!(!pair.cloud().shelf().held().contains_key("link"));
}

#[test]
fn one_program_syncs_a_folder_at_a_time() {
    let pair = Pair::new();
    let folder = pair.folder();
    {
        let _held = folder.lock().unwrap();
        assert_eq!(folder.lock().err().unwrap().code(), "losos::sync::running");
    }
    folder.lock().unwrap();
}

#[test]
fn a_folder_let_go_of_is_free_though_a_copy_of_the_lock_is_open() {
    let pair = Pair::new();
    let folder = pair.folder();
    let held = folder.lock().unwrap();
    // What a program being started has until it runs.
    let _copy = held.value().try_clone().unwrap();
    drop(held);
    folder.lock().unwrap();
}
