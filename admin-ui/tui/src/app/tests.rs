//! Finding, downloading and running `losos` for the app, against scripts
//! that stand in for it.

#![cfg(unix)]

use std::path::Path;

use sha2::{Digest, Sha256};

use super::Program;
use crate::commands::Event;
use crate::self_update::release::Machine;

/// Scripts and releases that stand in for `losos`.
struct Fake;

impl Fake {
    fn machine() -> Machine {
        Machine::build()
            .os("linux".into())
            .arch("x86_64".into())
            .key(None)
            .done()
    }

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

    /// A release whose binary is `script`, under a digest of `published`.
    fn release(script: &'static str, published: &'static str) -> String {
        let server = tiny_http::Server::http("127.0.0.1:0").unwrap();
        let base = format!("http://{}", server.server_addr().to_ip().unwrap());
        let here = base.clone();
        std::thread::spawn(move || {
            let name = "losos-linux-x86_64-v9.9.9";
            for request in server.incoming_requests() {
                let body = match request.url() {
                    "/binary" => script.to_string(),
                    "/digest" => hex::encode(Sha256::digest(published)),
                    _ => serde_json::json!({ "tag_name": "v9.9.9", "assets": [
                        { "name": name, "browser_download_url": format!("{here}/binary") },
                        { "name": format!("{name}.sha256"),
                          "browser_download_url": format!("{here}/digest") },
                    ]})
                    .to_string(),
                };
                let _ = request.respond(tiny_http::Response::from_string(body));
            }
        });
        base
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
fn the_published_losos_is_downloaded_and_runs() {
    let home = tempfile::tempdir().unwrap();
    let api = Fake::release(Fake::current(), Fake::current());
    let program = Program::download(&api, home.path(), &Fake::machine()).unwrap();
    assert_eq!(program.path(), home.path().join(".local/bin/losos"));
    let events: Vec<Event> = program.run(&["repos", "setup"]).unwrap().collect();
    assert!(matches!(&events[..], [
        Event::Approve { link, code },
        Event::Line { text },
    ] if link == "https://box/a" && code == "AB" && text == "--json repos setup"));
}

#[test]
fn a_download_that_is_not_the_published_file_is_not_kept() {
    let home = tempfile::tempdir().unwrap();
    let api = Fake::release(Fake::current(), "something else");
    let problem = Program::download(&api, home.path(), &Fake::machine()).unwrap_err();
    assert_eq!(problem.code(), "losos::self_update::sha256");
    assert!(!Program::home(home.path()).exists());
}

#[test]
fn a_release_without_auth_says_so() {
    let home = tempfile::tempdir().unwrap();
    let api = Fake::release(Fake::old(), Fake::old());
    let problem = Program::download(&api, home.path(), &Fake::machine()).unwrap_err();
    assert_eq!(problem.code(), "losos::app::too_old");
    assert!(problem.message().contains("v9.9.9"));
}

#[test]
fn a_computer_without_a_release_is_told_apart() {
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
fn a_download_still_open_elsewhere_is_waited_for() {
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
