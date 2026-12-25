//! The old session file carried into a new store: a factor keeps working,
//! one added since stays, a second run changes nothing, and the file is
//! left as it was.

use super::old_file::{OldFile, OldReport};
use crate::signon::factor::rows::{PasskeyRow, Rows};
use crate::signon::factor::seal::SealKey;
use crate::signon::sql::SqlDb;
use std::path::PathBuf;

/// An old session file and a new, empty store.
struct Move {
    dir: tempfile::TempDir,
    seal: SealKey,
    new: SqlDb,
}

impl Move {
    fn new() -> Move {
        let new = SqlDb::memory().expect("store");
        Rows::new(&new).create().expect("tables");
        Move {
            dir: tempfile::tempdir().expect("dir"),
            seal: SealKey::from_material(&[3_u8; 40]).expect("key"),
            new,
        }
    }

    fn path(&self) -> PathBuf {
        self.dir.path().join("sessions.sqlite3")
    }

    /// The old file with `write`'s rows in it, as SQLite leaves it.
    fn old(&self, write: impl FnOnce(&Rows<'_>)) {
        let db = SqlDb::local(losos_db::Connection::open(self.path()).expect("file"));
        let rows = Rows::new(&db);
        rows.create().expect("tables");
        write(&rows);
        drop(db);
        self.sqlite()
            .execute_batch("PRAGMA journal_mode = WAL; VACUUM")
            .expect("SQLite's file");
    }

    fn sqlite(&self) -> rusqlite::Connection {
        rusqlite::Connection::open(self.path()).expect("SQLite")
    }

    fn sealed(&self, name: &str) -> Vec<u8> {
        self.seal.seal(name, b"old secret").expect("sealed")
    }

    fn passkey(id: &[u8], name: &str) -> PasskeyRow {
        PasskeyRow {
            id: id.to_vec(),
            name: name.into(),
            label: "Laptop".into(),
            cose: vec![7, 8],
            sign_count: 41,
            created: 5,
            used: Some(9),
        }
    }

    fn carry(&self, names: &[&str]) -> OldReport {
        let names: Vec<String> = names.iter().map(|name| (*name).to_owned()).collect();
        let old = OldFile::open(&self.path()).expect("open");
        old.carry(&names, &self.seal, &Rows::new(&self.new))
            .expect("carry")
    }
}

#[test]
fn factors_come_over_whole_and_a_second_run_changes_nothing() {
    let moved = Move::new();
    let sealed = moved.sealed("eva");
    moved.old(|rows| {
        rows.put_app("eva", &sealed, 40, 5).expect("app");
        rows.handle_or("eva", b"her handle").expect("handle");
        for (id, rp_id, handle) in [
            (&b"made here"[..], None, None),
            (b"carried", Some("box.local"), Some(&b"older handle"[..])),
        ] {
            assert!(rows
                .carry_passkey(&Move::passkey(id, "eva"), rp_id, handle)
                .expect("passkey"));
        }
    });
    let before = std::fs::read(moved.path()).expect("read");
    let first = moved.carry(&["eva", "oma"]);
    assert_eq!((first.apps.carried, first.passkeys.carried), (1, 2));
    let rows = Rows::new(&moved.new);
    let app = rows.app("eva").expect("read").expect("kept");
    assert_eq!(
        (app.sealed, app.created, app.used_step),
        (sealed, 5, Some(40))
    );
    assert_eq!(
        rows.passkey(b"made here").expect("read"),
        Some(Move::passkey(b"made here", "eva"))
    );
    let handle = |id: &[u8]| rows.handle_of(id, "eva").expect("read");
    assert_eq!(handle(b"made here").as_deref(), Some(&b"her handle"[..]));
    assert_eq!(handle(b"carried").as_deref(), Some(&b"older handle"[..]));
    let serves = |id: &[u8]| rows.serves(id, "other.example").expect("read");
    assert!(serves(b"made here") && !serves(b"carried"));
    assert!(rows.use_step("eva", 41).expect("a code is used"));
    let second = moved.carry(&["eva", "oma"]);
    assert_eq!((second.apps.carried, second.passkeys.carried), (0, 0));
    assert_eq!((second.apps.present, second.passkeys.present), (1, 2));
    let app = rows.app("eva").expect("read").expect("kept");
    assert_eq!(app.used_step, Some(41));
    assert_eq!(std::fs::read(moved.path()).expect("read"), before);
}

#[test]
fn what_was_added_since_stays_and_the_old_passkey_keeps_its_handle() {
    let moved = Move::new();
    let sealed = moved.sealed("eva");
    moved.old(|rows| {
        rows.put_app("eva", &sealed, 40, 5).expect("app");
        rows.handle_or("eva", b"old handle").expect("handle");
        rows.add_passkey(&Move::passkey(b"old key", "eva"))
            .expect("passkey");
    });
    let rows = Rows::new(&moved.new);
    rows.put_app("eva", b"her new app", 90, 80).expect("app");
    rows.handle_or("eva", b"new handle").expect("handle");
    rows.add_passkey(&Move::passkey(b"new key", "eva"))
        .expect("passkey");
    let report = moved.carry(&["eva"]);
    assert_eq!((report.apps.present, report.passkeys.carried), (1, 1));
    let app = rows.app("eva").expect("read").expect("kept");
    assert_eq!(app.sealed, b"her new app");
    let handle = |id: &[u8]| rows.handle_of(id, "eva").expect("read");
    assert_eq!(handle(b"old key").as_deref(), Some(&b"old handle"[..]));
    assert_eq!(handle(b"new key").as_deref(), Some(&b"new handle"[..]));
}

#[test]
fn an_app_added_while_the_box_was_back_on_the_file_wins() {
    let moved = Move::new();
    let sealed = moved.sealed("eva");
    moved.old(|rows| rows.put_app("eva", &sealed, 40, 90).expect("app"));
    let rows = Rows::new(&moved.new);
    rows.put_app("eva", b"the app before", 20, 80).expect("app");
    assert_eq!(moved.carry(&["eva"]).apps.carried, 1);
    let app = rows.app("eva").expect("read").expect("kept");
    assert_eq!((app.sealed, app.created), (sealed, 90));
}

#[test]
fn an_app_no_key_opens_and_a_person_who_left_are_not_carried() {
    let moved = Move::new();
    let sealed = moved.sealed("oma");
    moved.old(|rows| {
        rows.put_app("eva", b"sealed with a lost key", 40, 5)
            .expect("app");
        rows.put_app("oma", &sealed, 40, 5).expect("app");
    });
    let report = moved.carry(&["eva"]);
    assert_eq!((report.unreadable, report.apps.carried), (1, 0));
    let rows = Rows::new(&moved.new);
    assert!(!rows.any("eva").expect("read") && !rows.any("oma").expect("read"));
}

#[test]
fn a_file_from_before_second_factors_has_none_and_a_missing_one_is_not_made() {
    let moved = Move::new();
    assert!(OldFile::open(&moved.path()).is_err());
    assert!(!moved.path().exists());
    let conn = rusqlite::Connection::open(moved.path()).expect("file");
    conn.execute_batch("CREATE TABLE sessions (digest TEXT PRIMARY KEY)")
        .expect("table");
    drop(conn);
    assert_eq!(moved.carry(&["eva"]), OldReport::default());
}

#[test]
fn what_a_power_cut_left_in_the_old_files_log_comes_over() {
    let moved = Move::new();
    let sealed = moved.sealed("eva");
    moved.old(|rows| rows.put_app("oma", b"x", 1, 1).expect("app"));
    let running = moved.sqlite();
    running
        .execute(
            "INSERT INTO totp (name, sealed, created, used_step) VALUES ('eva', ?1, 5, 40)",
            [&sealed],
        )
        .expect("row");
    let cut = Move::new();
    for ending in ["", "-wal"] {
        let name = format!("sessions.sqlite3{ending}");
        std::fs::copy(moved.dir.path().join(&name), cut.dir.path().join(&name)).expect("copy");
    }
    assert_eq!(cut.carry(&["eva"]).apps.carried, 1);
    assert!(cut.dir.path().join("sessions.sqlite3-wal").exists());
    let app = Rows::new(&cut.new).app("eva").expect("read").expect("kept");
    assert_eq!(app.sealed, sealed);
}
