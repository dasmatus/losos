use super::*;

#[test]
fn connect_joins_group_links_with_sent_invitation() {
    let dir = tempfile::tempdir().unwrap();
    let file = Fake::users_file(&dir, r#"{"alice":3}"#);
    let transport = MockTransport::new(vec![Fake::active(), Fixture::SentInvitationGroup.resp()]);
    let bridge = Bridge::new(transport.clone(), file);
    let link_fixture = Fixture::GroupLinkCreated.resp();
    let link = link_fixture["groupLink"]["connLinkContact"]["connShortLink"]
        .as_str()
        .unwrap()
        .to_string();
    bridge.connect("alice", "Alice", &link).unwrap();
    let commands = transport.recorded();
    assert_eq!(commands[0], "/_user 3");
    assert_eq!(commands[1], format!("/connect {link}"));
}

#[test]
fn connect_accepts_sent_confirmation_and_contact_already_exists() {
    let dir = tempfile::tempdir().unwrap();
    let file = Fake::users_file(&dir, r#"{"alice":3}"#);
    let transport = MockTransport::new(vec![
        Fake::active(),
        Fixture::SentConfirmation.resp(),
        Fake::active(),
        json!({ "type": "contactAlreadyExists" }),
    ]);
    let bridge = Bridge::new(transport, file);
    bridge
        .connect("alice", "Alice", "https://smp6.simplex.im/i#x")
        .unwrap();
    bridge
        .connect("alice", "Alice", "https://smp6.simplex.im/i#x")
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
        assert!(Typed(link).is_link(), "link {link:?} was refused");
    }
}

#[test]
fn invalid_links_refused_without_sending_anything() {
    let dir = tempfile::tempdir().unwrap();
    let transport = MockTransport::new(vec![]);
    let bridge = Bridge::new(transport.clone(), dir.path().join("users.json"));

    let too_long = format!("https://example.com/i#{}", "x".repeat(2048));
    let mut invalid = vec!["".to_string(), "http://example.com/i#x".to_string()];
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
        let result = bridge.connect("alice", "Alice", link);
        assert!(
            matches!(result, Err(Error::Invalid(_))),
            "link {link:?} was not refused"
        );
    }
    assert!(transport.recorded().is_empty(), "nothing was sent");
}

#[test]
fn invalid_and_oversized_text_refused_without_sending_anything() {
    let dir = tempfile::tempdir().unwrap();
    let transport = MockTransport::new(vec![]);
    let bridge = Bridge::new(transport.clone(), dir.path().join("users.json"));

    let invalid = ["", "a\0b"];
    for text in invalid {
        let result = bridge.send("alice", "Alice", ChatRef::Contact(3), text);
        assert!(matches!(result, Err(Error::Invalid(_))));
    }
    let oversized = "a".repeat(Limit::TextChars.most() + 1);
    let result = bridge.send("alice", "Alice", ChatRef::Contact(3), &oversized);
    assert!(matches!(result, Err(Error::Invalid(_))));
    let result = bridge.send("alice", "Alice", ChatRef::Contact(-1), "hello");
    assert!(matches!(result, Err(Error::Invalid(_))));
    assert!(transport.recorded().is_empty(), "nothing was sent");
}

#[test]
fn chat_cmd_error_is_typed_and_carries_only_the_error_type() {
    let dir = tempfile::tempdir().unwrap();
    let file = Fake::users_file(&dir, r#"{"alice":3}"#);
    let transport = MockTransport::new(vec![
        Fake::active(),
        Fake::chat_cmd_error("differentActiveUser"),
    ]);
    let bridge = Bridge::new(transport, file);
    let err = bridge.contacts("alice", "Alice").unwrap_err();
    match &err {
        Error::ChatCmdError(error_type) => assert_eq!(error_type, "differentActiveUser"),
        other => panic!("wrong error {other:?}"),
    }
    let shown = err.to_string();
    assert!(!shown.contains("SECRET MESSAGE TEXT"));
    assert!(!shown.contains("SECRET DISPLAY NAME"));
}

#[test]
fn ws_transport_refuses_non_loopback_address() {
    let transport = WsTransport::new("192.0.2.1:5225".to_string());
    let err = transport.call("/users").unwrap_err();
    assert!(matches!(err, Error::NotLoopback));
    assert!(matches!(
        WsTransport::new("example.com:5225".to_string())
            .call("/users")
            .unwrap_err(),
        Error::NotLoopback
    ));
    assert!(WsTransport::loopback("127.0.0.1:5225").is_some());
    assert!(WsTransport::loopback("[::1]:5225").is_some());
    assert!(WsTransport::loopback("localhost:5225").is_none());
    assert!(WsTransport::loopback("127.0.0.1:5225")
        .unwrap()
        .ip()
        .is_loopback());
}
