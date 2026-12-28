//! Reading and removing second factors where `losos-login` keeps them.

use super::{Factors, Login};
use crate::people::{Listed, TWO_FACTOR};
use crate::signon::factor::rows::PasskeyRow;
use crate::signon::sql::mock::Mock;
use crate::signon::store::Store;

#[test]
fn factors_are_read_from_and_removed_from_losos_logins_store() {
    let dir = assert_fs::TempDir::new().unwrap();
    let mock = Mock::start();
    let login = Login::with_rqlite(dir.path(), mock.access()).unwrap();
    let store = Store::rqlite(mock.access()).unwrap();
    assert_eq!(login.factors("eva"), Factors::default());
    store
        .rows(|rows| {
            rows.put_app("eva", b"sealed", 1, 10)?;
            rows.add_passkey(
                &PasskeyRow::build()
                    .id(vec![1])
                    .name("eva".into())
                    .label("Phone".into())
                    .cose(vec![])
                    .sign_count(0)
                    .created(10)
                    .used(None)
                    .done(),
            )
        })
        .unwrap();
    assert_eq!(
        login.factors("eva"),
        Factors::new(true, vec!["Phone".into()])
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
    let mock = Mock::start();
    let store = Store::rqlite(mock.access()).unwrap();
    store
        .rows(|rows| rows.put_app("eva", b"sealed", 1, 10))
        .unwrap();
    let eva = [Listed::build()
        .name("eva".into())
        .display_name("Eva".into())
        .email(String::new())
        .groups(vec![TWO_FACTOR.into()])
        .disabled(false)
        .done()];
    let login = Login::with_rqlite(dir.path(), mock.access()).unwrap();
    assert_eq!(login.marks(&eva, 10).unwrap()["eva"], [TWO_FACTOR]);
    drop(mock);
    assert!(login.marks(&eva, 10).is_err());
    assert!(login.reset_factors("eva").is_err());
}
