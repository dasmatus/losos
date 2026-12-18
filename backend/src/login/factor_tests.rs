//! Reading and removing second factors where `losos-login` keeps them.

use super::{Factors, Login};
use crate::signon::factor::rows::PasskeyRow;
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
