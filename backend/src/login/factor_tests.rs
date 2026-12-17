//! Reading and removing second factors where each sign-in service keeps
//! them: Authelia's database, and `losos-login`'s session file.

use super::own_store::OwnStore;
use super::sqlite_file::SqliteFile;
use super::{Factors, Login, SignIn, Source};
use crate::signon::factor::rows::PasskeyRow;
use crate::signon::store::Store;

#[test]
fn factors_are_read_from_and_removed_from_authelias_database() {
    let dir = assert_fs::TempDir::new().unwrap();
    let db_path = dir.path().join("db.sqlite3");
    let login = Login::new(dir.path(), &db_path, dir.path().join("notes"));
    assert_eq!(login.factors("eva"), Factors::default(), "no database yet");
    let db = rusqlite::Connection::open(&db_path).unwrap();
    db.execute_batch(
        "CREATE TABLE totp_configurations (id INTEGER PRIMARY KEY, username TEXT, secret BLOB);
         CREATE TABLE totp_history (id INTEGER PRIMARY KEY, username TEXT, step TEXT);
         INSERT INTO totp_history (username, step) VALUES ('eva', '1'), ('oma', '1');
         CREATE TABLE webauthn_credentials (id INTEGER PRIMARY KEY, created_at INTEGER, username TEXT, description TEXT);
         INSERT INTO totp_configurations (username, secret) VALUES ('eva', x'00');
         INSERT INTO webauthn_credentials (created_at, username, description) VALUES (2, 'eva', 'phone'), (1, 'eva', 'laptop'), (1, 'oma', 'key');",
    )
    .unwrap();
    drop(db);
    assert_eq!(
        login.factors("eva"),
        Factors {
            app: true,
            passkeys: vec!["laptop".into(), "phone".into()],
            service: SignIn::Authelia,
        }
    );
    assert!(login.factors("matus").passkeys.is_empty());
    login.reset_factors("eva").unwrap();
    assert!(!login.factors("eva").any());
    assert_eq!(login.factors("oma").passkeys, vec!["key".to_string()]);
    let history = |name: &str| -> i64 {
        rusqlite::Connection::open(&db_path)
            .unwrap()
            .query_row(
                "SELECT COUNT(*) FROM totp_history WHERE username = ?1",
                [name],
                |r| r.get(0),
            )
            .unwrap()
    };
    assert_eq!((history("eva"), history("oma")), (0, 1));
}

#[test]
fn factors_are_read_from_and_removed_from_losos_logins_file() {
    let dir = assert_fs::TempDir::new().unwrap();
    let path = dir.path().join("sessions.sqlite3");
    let own = || Source::LososLogin(OwnStore::new(SqliteFile::new(&path)));
    let login =
        Login::new(dir.path(), dir.path().join("db"), dir.path().join("notes")).with_source(own());
    assert_eq!(
        login.factors("eva").service,
        SignIn::LososLogin,
        "no file yet"
    );
    let store = Store::open(&path).unwrap();
    store
        .rows(|rows| {
            rows.put_app("eva", b"sealed", 1, 10)?;
            rows.add_passkey(&PasskeyRow {
                id: vec![1],
                name: "eva".into(),
                label: "Phone".into(),
                cose: vec![],
                sign_count: 0,
                created: 10,
                used: None,
            })
        })
        .unwrap();
    assert_eq!(
        login.factors("eva"),
        Factors {
            app: true,
            passkeys: vec!["Phone".into()],
            service: SignIn::LososLogin,
        }
    );
    login.reset_factors("eva").unwrap();
    assert!(!login.factors("eva").any());
    assert!(
        !store.rows(|rows| rows.any("eva")).unwrap(),
        "the service sees it too"
    );
}
