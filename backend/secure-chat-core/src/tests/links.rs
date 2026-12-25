use super::*;

#[test]
fn connect_joins_group_links_with_sent_invitation() {
    let file = Shelf::with(r#"{"alice":3}"#);
    let transport = MockTransport::new(vec![Fake::active(), Fixture::SentInvitationGroup.resp()]);
    let mut bridge = Bridge::new(transport.clone(), file);
    let link_fixture = Fixture::GroupLinkCreated.resp();
    let link = link_fixture["groupLink"]["connLinkContact"]["connShortLink"]
        .as_str()
        .unwrap()
        .to_string();
    bridge
        .connect("alice", "Alice", Typed::new(&link).link().unwrap())
        .unwrap();
    let commands = transport.recorded();
    assert_eq!(commands[0], "/_user 3");
    assert_eq!(commands[1], format!("/connect {link}"));
}

#[test]
fn connect_accepts_sent_confirmation_and_contact_already_exists() {
    let file = Shelf::with(r#"{"alice":3}"#);
    let transport = MockTransport::new(vec![
        Fake::active(),
        Fixture::SentConfirmation.resp(),
        Fake::active(),
        json!({ "type": "contactAlreadyExists" }),
    ]);
    let mut bridge = Bridge::new(transport, file);
    bridge
        .connect(
            "alice",
            "Alice",
            Typed::new("https://smp6.simplex.im/i#x").link().unwrap(),
        )
        .unwrap();
    bridge
        .connect(
            "alice",
            "Alice",
            Typed::new("https://smp6.simplex.im/i#x").link().unwrap(),
        )
        .unwrap();
}

#[test]
fn valid_links_accepted() {
    for link in [
        "https://example.com/i#x",
        "https://example.com/a#x",
        "https://example.com/c#x",
        "https://example.com/g#x",
        "https://smp6.simplex.im/i#SSfIclbOMQ1t6z_AmU-7p_3WBd5qwDbA/Uvl8jpZVrREkCc7e3NM0koTNo6DpMXZsYMni9tIeca0",
        "https://example.com:5225/i#x",
        "simplex:/invitation#x",
        "simplex:/a#x",
        "simplex:/c#x",
        "simplex:/g#x",
        "simplex:/invitation#/?v=6-8",
    ] {
        assert!(Typed::new(link).is_link(), "link {link:?} was refused");
    }
}

#[test]
fn invalid_links_refused() {
    let too_long = format!("https://example.com/i#{}", "x".repeat(2048));
    let mut invalid = vec![String::new(), "http://example.com/i#x".to_string()];
    invalid.extend([
        "HTTPS://example.com/i#x".into(),
        "https://example.com/i".into(),
        "https://example.com/i#".into(),
        "https://example.com/x#x".into(),
        "https://example.com/i#x extra".into(),
        "https://example.com/i#x\n".into(),
        "https://example.com/i#x\r".into(),
        "https://example.com/i#x\0".into(),
        "https:///i#x".into(),
        "https://user@example.com/i#x".into(),
        "https://example.com/i#x".replace("example", "exa mple"),
        "simplex:".into(),
        "simplex:/".into(),
        "simplex://invitation#x".into(),
        "simplex:/invitation#x y".into(),
        "simplex:/invitation#x\n".into(),
        too_long,
    ]);

    for link in &invalid {
        let result = Typed::new(link).link();
        assert!(
            matches!(result, Err(Error::Invalid(_))),
            "link {link:?} was not refused"
        );
    }
}

#[test]
fn invalid_and_oversized_text_refused() {
    let invalid = ["", "a\0b"];
    for text in invalid {
        let result = Outgoing::checked(ChatRef::Contact(3), text);
        assert!(matches!(result, Err(Error::Invalid(_))));
    }
    let oversized = "a".repeat(Limit::TextChars.most() + 1);
    let result = Outgoing::checked(ChatRef::Contact(3), &oversized);
    assert!(matches!(result, Err(Error::Invalid(_))));
    let result = Outgoing::checked(ChatRef::Contact(-1), "hello");
    assert!(matches!(result, Err(Error::Invalid(_))));
    for (chat, after) in [(-1, None), (3, Some(-1))] {
        let result = Page::checked(ChatRef::Contact(chat), after);
        assert!(matches!(result, Err(Error::Invalid(_))));
    }
}

#[test]
fn chat_cmd_error_is_typed_and_carries_only_the_error_type() {
    let file = Shelf::with(r#"{"alice":3}"#);
    let transport = MockTransport::new(vec![
        Fake::active(),
        Fake::chat_cmd_error("differentActiveUser"),
    ]);
    let mut bridge = Bridge::new(transport, file);
    let err = bridge.contacts("alice", "Alice").unwrap_err();
    match &err {
        Error::ChatCmdError(error_type) => assert_eq!(error_type, "differentActiveUser"),
        other => panic!("wrong error {other:?}"),
    }
    let shown = err.to_string();
    assert!(!shown.contains("SECRET MESSAGE TEXT"));
    assert!(!shown.contains("SECRET DISPLAY NAME"));
}
