use super::*;

#[test]
fn profile_created_then_reused_from_the_users_file() {
    let file = Shelf::default();

    let first = MockTransport::new(vec![
        Fake::active_user(4),
        Fake::active(),
        Fixture::ContactsList.resp(),
    ]);
    let mut bridge = Bridge::new(first.clone(), file.clone());
    let _ = bridge.contacts("alice", "Alice").unwrap();

    let create = format!(
        "/_create user {}",
        serde_json::to_string(&json!({
            "profile": { "displayName": "Alice", "fullName": "" },
            "pastTimestamp": false,
        }))
        .unwrap()
    );
    let commands = first.recorded();
    assert_eq!(commands.first(), Some(&create));
    assert_eq!(commands.get(1), Some(&"/_user 4".to_string()));
    assert_eq!(commands.get(2), Some(&"/_contacts 4".to_string()));

    assert_eq!(file.saved().get("alice"), Some(&4));

    let second = MockTransport::new(vec![Fake::active(), Fixture::ContactsList.resp()]);
    let mut bridge = Bridge::new(second.clone(), file.clone());
    let _ = bridge.contacts("alice", "Alice").unwrap();
    let commands = second.recorded();
    assert!(!commands
        .iter()
        .any(|item| item.starts_with("/_create user")));
    assert_eq!(commands.first(), Some(&"/_user 4".to_string()));
}

#[test]
fn display_name_is_json_escaped() {
    let file = Shelf::default();
    let shown = "Alice \"The\" \n Bob\\";
    let transport = MockTransport::new(vec![
        Fake::active_user(2),
        Fake::active(),
        Fixture::ContactsList.resp(),
    ]);
    let mut bridge = Bridge::new(transport.clone(), file);
    let _ = bridge.contacts("alice", shown).unwrap();
    let create = transport
        .recorded()
        .into_iter()
        .find(|item| item.starts_with("/_create user "))
        .unwrap();
    let payload: Value = serde_json::from_str(create.trim_start_matches("/_create user ")).unwrap();
    assert_eq!(payload["profile"]["displayName"], shown);
    assert_eq!(payload["profile"]["fullName"], "");
    assert_eq!(payload["pastTimestamp"], false);
}

#[test]
fn user_switched_before_every_per_user_command() {
    let file = Shelf::with(r#"{"alice":3}"#);
    let transport = MockTransport::new(vec![
        Fake::active(),
        Fixture::ContactsList.resp(),
        Fake::active(),
        Fixture::Invitation.resp(),
        Fake::active(),
        Fixture::SentConfirmation.resp(),
        Fake::active(),
        Fixture::ApiChat.resp(),
        Fake::active(),
        Fixture::NewChatItemsSent.resp(),
    ]);
    let mut bridge = Bridge::new(transport.clone(), file);

    let _ = bridge.contacts("alice", "Alice").unwrap();
    let _ = bridge.invite("alice", "Alice").unwrap();
    bridge
        .connect(
            "alice",
            "Alice",
            Typed::new("https://smp6.simplex.im/i#x").link().unwrap(),
        )
        .unwrap();
    let _ = bridge
        .messages(
            "alice",
            "Alice",
            Page::checked(ChatRef::Contact(3), None).unwrap(),
        )
        .unwrap();
    let _ = bridge
        .send(
            "alice",
            "Alice",
            Outgoing::checked(ChatRef::Contact(3), "hello bob").unwrap(),
        )
        .unwrap();

    let commands = transport.recorded();
    assert_eq!(commands.len(), 10, "{commands:?}");
    for pair in commands.chunks(2) {
        assert_eq!(pair[0], "/_user 3", "{commands:?}");
    }
    let per_user: Vec<&str> = commands.chunks(2).map(|pair| pair[1].as_str()).collect();
    assert_eq!(per_user[0], "/_contacts 3");
    assert_eq!(per_user[1], "/_connect 3");
    assert_eq!(per_user[2], "/connect https://smp6.simplex.im/i#x");
    assert_eq!(per_user[3], "/_get chat @3 count=100");
    assert!(per_user[4].starts_with("/_send @3 json "));
}

#[test]
fn invite_returns_conn_short_link() {
    let file = Shelf::with(r#"{"alice":3}"#);
    let transport = MockTransport::new(vec![Fake::active(), Fixture::Invitation.resp()]);
    let mut bridge = Bridge::new(transport, file);
    let link = bridge.invite("alice", "Alice").unwrap();
    let fixture = Fixture::Invitation.resp();
    let expected = fixture["connLinkInvitation"]["connShortLink"]
        .as_str()
        .unwrap();
    assert_eq!(link, expected);
    assert!(link.starts_with("https://"));
}

#[test]
fn contacts_parsed_from_contacts_list() {
    let file = Shelf::with(r#"{"alice":3}"#);
    let transport = MockTransport::new(vec![Fake::active(), Fixture::ContactsList.resp()]);
    let mut bridge = Bridge::new(transport, file);
    let contacts = bridge.contacts("alice", "Alice").unwrap();
    assert_eq!(
        contacts,
        vec![Contact::build()
            .id(3)
            .name("bob".to_string())
            .ready(true)
            .done()]
    );
}

#[test]
fn messages_parsed_from_api_chat() {
    let file = Shelf::with(r#"{"alice":3}"#);
    let transport = MockTransport::new(vec![Fake::active(), Fixture::ApiChat.resp()]);
    let mut bridge = Bridge::new(transport.clone(), file);
    let messages = bridge
        .messages(
            "alice",
            "Alice",
            Page::checked(ChatRef::Contact(3), None).unwrap(),
        )
        .unwrap();
    let hello = messages
        .iter()
        .find(|item| *item.text() == "hello bob")
        .unwrap();
    assert!(!hello.mine(), "directRcv is not mine");
    assert_eq!(*hello.text(), "hello bob");
    assert_eq!(hello.id(), 8);
    assert_eq!(*hello.at(), "2026-12-11T10:10:13Z");
    assert_eq!(*hello.from(), "alice");
    let commands = transport.recorded();
    assert_eq!(commands.last().unwrap(), "/_get chat @3 count=100");
}

#[test]
fn messages_after_uses_after_pagination() {
    let file = Shelf::with(r#"{"alice":3}"#);
    let transport = MockTransport::new(vec![Fake::active(), Fixture::ApiChat.resp()]);
    let mut bridge = Bridge::new(transport.clone(), file);
    let _ = bridge
        .messages(
            "alice",
            "Alice",
            Page::checked(ChatRef::Contact(3), Some(5)).unwrap(),
        )
        .unwrap();
    assert_eq!(
        transport.recorded().last().unwrap(),
        "/_get chat @3 after=5 count=100"
    );
}
