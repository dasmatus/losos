use super::Viewers;
use crate::cloud::store::Store;
use std::collections::BTreeSet;
use std::io::BufReader;
use std::os::unix::net::UnixListener;
use std::path::Path;

/// A share as an older build wrote it, with SQLite.
fn share(root: &Path, id: &str, file: i64, folder: bool, person: &str, how: &str) {
    std::fs::create_dir_all(root.join(".mesh")).unwrap();
    let old = rusqlite::Connection::open(root.join(".mesh/mesh.db")).unwrap();
    old.execute_batch(
        "CREATE TABLE IF NOT EXISTS outgoing (id TEXT PRIMARY KEY, owner TEXT, file_id INTEGER,
         folder INTEGER, recipient TEXT, perm TEXT, state TEXT)",
    )
    .unwrap();
    let (perm, state) = how.split_once(' ').unwrap();
    old.execute(
        "INSERT INTO outgoing VALUES (?1, 'notshared', ?2, ?3, ?4, ?5, ?6)",
        rusqlite::params![id, file, folder, person, perm, state],
    )
    .unwrap();
}

/// A store with `Trip/plan.md` in it: its folder's id and its own.
fn trip(root: &Path) -> (i64, i64) {
    let store = Store::open(root).unwrap();
    store.ensure_home("notshared").unwrap();
    let folder = store.mkdir("notshared", "Trip").unwrap().id();
    let plan = store.write_bytes("notshared", "Trip/plan.md", b"1");
    (folder, plan.unwrap().entry().id())
}

fn names(of: &[&str]) -> BTreeSet<String> {
    of.iter().map(|name| (*name).to_owned()).collect()
}

#[test]
fn those_with_an_accepted_share_of_it_or_of_its_folder_see_it() {
    let dir = tempfile::tempdir().unwrap();
    let (folder, plan) = trip(dir.path());
    assert_eq!(
        Viewers::look_up(dir.path(), plan).unwrap().recipients,
        names(&[]),
        "a box that shared nothing yet"
    );
    share(
        dir.path(),
        "1",
        plan,
        false,
        "eva@a.example",
        "edit accepted",
    );
    share(
        dir.path(),
        "2",
        folder,
        true,
        "sam@a.example",
        "read accepted",
    );
    share(
        dir.path(),
        "3",
        folder,
        true,
        "gone@a.example",
        "none accepted",
    );
    share(
        dir.path(),
        "4",
        plan,
        false,
        "asked@a.example",
        "read pending",
    );
    share(
        dir.path(),
        "5",
        999,
        true,
        "else@a.example",
        "read accepted",
    );
    let found = Viewers::look_up(dir.path(), plan).unwrap();
    assert_eq!(found.name, "plan.md");
    assert_eq!(found.recipients, names(&["eva@a.example", "sam@a.example"]));
    assert_eq!(
        Viewers::look_up(dir.path(), folder).unwrap().recipients,
        names(&["sam@a.example"])
    );
    assert_eq!(
        found.ids("@matus:box.example", "box.example"),
        names(&["@matus:box.example", "@eva:a.example", "@sam:a.example"])
    );
}

#[test]
fn a_question_over_the_socket_is_answered() {
    let dir = tempfile::tempdir().unwrap();
    let (_, plan) = trip(dir.path());
    let socket = dir.path().join("viewers.sock");
    let listener = UnixListener::bind(&socket).unwrap();
    let root = dir.path().to_owned();
    let served = std::thread::spawn(move || {
        for _ in 0..2 {
            let (stream, _) = listener.accept().unwrap();
            Viewers::answer(&root, BufReader::new(&stream), &stream).unwrap();
        }
    });
    assert_eq!(Viewers::ask(&socket, plan).unwrap().name, "plan.md");
    assert!(Viewers::ask(&socket, 999).is_err(), "no such document");
    served.join().unwrap();
}
