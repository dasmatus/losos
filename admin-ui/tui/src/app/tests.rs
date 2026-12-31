//! Finding, installing and running `losos` for the app, against scripts
//! that stand in for it.

#![cfg(unix)]

use std::path::Path;

use super::Program;
use crate::commands::Event;

/// Scripts that stand in for `losos`.
struct Fake;

impl Fake {
    /// A `losos` that knows `auth` and answers with two events and a stray line.
    fn current() -> &'static str {
        "#!/bin/sh\n\
     [ \"$1\" = auth ] && exit 0\n\
     echo '{\"event\":\"approve\",\"link\":\"https://box/a\",\"code\":\"AB\"}'\n\
     echo 'not an event'\n\
     echo \"{\\\"event\\\":\\\"line\\\",\\\"text\\\":\\\"$*\\\"}\"\n"
    }

    fn old() -> &'static str {
        "#!/bin/sh\nexit 2\n"
    }

    fn put(dir: &Path, script: &str) {
        use std::os::unix::fs::PermissionsExt;
        std::fs::create_dir_all(dir).unwrap();
        let path = dir.join("losos");
        std::fs::write(&path, script).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
}

#[test]
fn an_old_losos_on_the_path_is_passed_over() {
    let dir = tempfile::tempdir().unwrap();
    let (home, first, second) = (
        dir.path().join("home"),
        dir.path().join("old"),
        dir.path().join("new"),
    );
    let search = std::env::join_paths([&first, &second]).unwrap();
    assert_eq!(Program::find(&home, &search), None);
    Fake::put(&first, Fake::old());
    assert_eq!(Program::find(&home, &search), None);
    Fake::put(&home.join(".local/bin"), Fake::current());
    let found = Program::find(&home, &search).unwrap();
    assert_eq!(found.path(), Program::home(&home));
    Fake::put(&second, Fake::current());
    let found = Program::find(&home, &search).unwrap();
    assert_eq!(found.path(), second.join("losos"));
}

#[test]
fn the_carried_losos_is_copied_and_runs_without_the_app() {
    let dir = tempfile::tempdir().unwrap();
    let (app, home) = (dir.path().join("app"), dir.path().join("home"));
    Fake::put(&app, Fake::current());
    let program = Program::install(&app.join("losos"), &home).unwrap();
    std::fs::remove_dir_all(&app).unwrap();
    assert_eq!(program.path(), home.join(".local/bin/losos"));
    let events: Vec<Event> = program.run(&["repos", "setup"]).unwrap().collect();
    assert!(matches!(&events[..], [
        Event::Approve { link, code },
        Event::Line { text },
    ] if link == "https://box/a" && code == "AB" && text == "--json repos setup"));
}

#[test]
fn an_old_losos_at_home_is_replaced_by_the_carried_one() {
    let dir = tempfile::tempdir().unwrap();
    let (app, home) = (dir.path().join("app"), dir.path().join("home"));
    Fake::put(&app, Fake::current());
    Fake::put(&home.join(".local/bin"), Fake::old());
    let program = Program::install(&app.join("losos"), &home).unwrap();
    assert_eq!(
        Program::find(&home, std::ffi::OsStr::new("")),
        Some(program)
    );
}

#[test]
fn an_app_that_carries_no_losos_says_so_and_writes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let problem = Program::install(&dir.path().join("losos"), dir.path()).unwrap_err();
    assert_eq!(problem.code(), "losos::app::carried");
    assert!(!dir.path().join(".local").exists());
}

#[test]
fn a_carried_losos_that_does_not_start_is_named() {
    let dir = tempfile::tempdir().unwrap();
    let (app, home) = (dir.path().join("app"), dir.path().join("home"));
    Fake::put(&app, Fake::old());
    let problem = Program::install(&app.join("losos"), &home).unwrap_err();
    assert_eq!(problem.code(), "losos::app::no_start");
    assert!(problem.message().contains(".local/bin/losos"));
}

#[test]
fn a_computer_without_a_losos_is_told_apart() {
    assert!(Program::published("linux", "x86_64"));
    assert!(!Program::published("linux", "aarch64"));
    assert!(!Program::published("macos", "x86_64"));
}

#[test]
fn a_stopped_losos_ends_its_events() {
    let dir = tempfile::tempdir().unwrap();
    Fake::put(
        &dir.path().join(".local/bin"),
        "#!/bin/sh\n[ \"$1\" = auth ] && exit 0\necho '{\"event\":\"line\",\"text\":\"up\"}'\nexec sleep 60\n",
    );
    let program = Program::find(dir.path(), std::ffi::OsStr::new("")).unwrap();
    let mut running = program.run(&[]).unwrap();
    assert!(running.next().is_some());
    running.stopper().stop();
    assert!(running.next().is_none());
}

#[test]
fn what_is_installed_beside_losos_is_found_by_it() {
    let dir = tempfile::tempdir().unwrap();
    let bin = dir.path().join(".local/bin");
    Fake::put(
        &bin,
        "#!/bin/sh\n[ \"$1\" = auth ] && exit 0\necho \"{\\\"event\\\":\\\"line\\\",\\\"text\\\":\\\"$PATH\\\"}\"\n",
    );
    let program = Program::find(dir.path(), std::ffi::OsStr::new("")).unwrap();
    let events: Vec<Event> = program.run(&[]).unwrap().collect();
    let own = bin.to_str().unwrap();
    assert!(matches!(&events[..], [Event::Line { text }] if text.ends_with(own)));
}

#[test]
fn a_copy_still_open_elsewhere_is_waited_for() {
    let dir = tempfile::tempdir().unwrap();
    Fake::put(&dir.path().join(".local/bin"), Fake::current());
    let path = Program::home(dir.path());
    let writer = std::fs::OpenOptions::new().append(true).open(&path);
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(150));
        drop(writer);
    });
    assert!(Program::find(dir.path(), std::ffi::OsStr::new("")).is_some());
}
