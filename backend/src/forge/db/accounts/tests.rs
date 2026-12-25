//! What the accounts do while another program holds the file.

use crate::forge::db::Store;

#[test]
fn a_known_person_signs_in_while_the_file_is_held() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("git.db");
    let store = Store::open(&path).unwrap();
    store.ensure_user("jana", "Jana Novak", "").unwrap();
    let mut held = losos_db::Open::new().shared().at(&path).unwrap();
    let _writing = held.write().unwrap();
    let user = store.ensure_user("Jana", "Jana Novak", "").unwrap();
    assert_eq!(*user.login(), "jana");
    let renamed = store.ensure_user("jana", "Jana Mala", "");
    assert!(renamed.is_err(), "a new name has to wait for the file");
}
