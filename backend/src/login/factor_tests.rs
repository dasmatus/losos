//! Reading and removing second factors where `losos-login` keeps them.

use super::{Factors, Login};
use crate::people::{Listed, TWO_FACTOR};
use crate::signon::factor::rows::PasskeyRow;
use crate::signon::sql::RqliteAt;
use crate::signon::store::Store;

#[test]
fn factors_are_read_from_and_removed_from_losos_logins_file() {
    let dir = assert_fs::TempDir::new().unwrap();
    let path = dir.path().join("sessions.sqlite3");
    let login = Login::new(dir.path(), &path);
    assert_eq!(login.factors("eva"), Factors::default(), "no file yet");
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
        }
    );
    login.reset_factors("eva").unwrap();
    assert!(!login.factors("eva").any());
    assert!(
        !store.rows(|rows| rows.any("eva")).unwrap(),
        "the service sees it too"
    );
}

#[test]
fn a_store_that_cannot_be_read_is_not_a_person_without_factors() {
    let dir = assert_fs::TempDir::new().unwrap();
    let path = dir.path().join("sessions.sqlite3");
    let store = Store::open(&path).unwrap();
    store
        .rows(|rows| rows.put_app("eva", b"sealed", 1, 10))
        .unwrap();
    let eva = [Listed {
        name: "eva".into(),
        display_name: "Eva".into(),
        email: String::new(),
        groups: vec![TWO_FACTOR.into()],
        disabled: false,
    }];
    let login = Login::new(dir.path(), &path);
    assert_eq!(login.marks(&eva, 10).unwrap()["eva"], [TWO_FACTOR]);
    // Nothing answers on the discard port.
    let access = RqliteAt {
        url: "https://127.0.0.1:9".into(),
        password_file: dir.path().join("password"),
        certificate: dir.path().join("cert.pem"),
    };
    std::fs::write(&access.password_file, "the-password").unwrap();
    let made = rcgen::generate_simple_self_signed(["losos-rqlite".to_string()]).unwrap();
    std::fs::write(&access.certificate, made.cert.pem()).unwrap();
    let down = Login::with_rqlite(dir.path(), &access).unwrap();
    assert!(down.marks(&eva, 10).is_err());
    let broken = dir.path().join("broken.sqlite3");
    std::fs::write(&broken, "not a database, whatever its name says").unwrap();
    assert!(Login::new(dir.path(), &broken).marks(&eva, 10).is_err());
}
