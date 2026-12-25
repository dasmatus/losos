use super::ChatRoom;

#[test]
fn an_id_with_no_server_is_joined_over_this_box() {
    let hashed = "!Nm-jCFJ2koH0EWUp1O-cQBdALxPqbJYVUnshdvZTtw0";
    let own = Some("mattbox.local");
    assert!(ChatRoom::takes(hashed));
    assert_eq!(ChatRoom::server(hashed, own).as_deref(), own);
    assert_eq!(ChatRoom::server(hashed, None), None);
    let named = ChatRoom::server("!abc:kitchenbox.local", own);
    assert_eq!(named.as_deref(), Some("kitchenbox.local"));
}

#[test]
fn an_id_that_is_no_rooms_is_refused() {
    assert!(ChatRoom::takes("!abc:mattbox.local"));
    assert!(!ChatRoom::takes("!abc:matt_box/x"));
    assert!(!ChatRoom::takes("not a room"));
}
