use super::*;

#[test]
fn a_blank_users_document_is_an_empty_one_and_a_broken_one_an_error() {
    let mock = MockTransport::new(vec![Fake::active_user(4), Fake::active()]);
    let file = Shelf::with(" \n");
    let mut bridge = Bridge::new(mock, file.clone());
    assert!(bridge.contacts("alice", "Alice").is_err());
    assert_eq!(file.saved(), BTreeMap::from([("alice".to_string(), 4)]));

    let mock = MockTransport::new(vec![]);
    let mut bridge = Bridge::new(mock.clone(), Shelf::with("{"));
    let broken = bridge.contacts("alice", "Alice");
    assert!(matches!(broken, Err(Error::Storage)));
    assert!(mock.recorded().is_empty(), "nothing was sent");
}
