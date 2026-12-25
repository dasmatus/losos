use super::*;

#[test]
fn a_server_keeps_the_key_it_first_answered_with() {
    let store = Store::in_memory().unwrap();
    keep_key(&store, "kitchenbox.local", "k1").unwrap();
    keep_key(&store, "KITCHENBOX.local", "k1").unwrap();
    assert!(matches!(
        keep_key(&store, "kitchenbox.local", "k2"),
        Err(AskError::KeyChanged(_))
    ));
}
