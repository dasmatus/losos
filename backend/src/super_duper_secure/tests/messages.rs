use super::*;

#[test]
fn send_builds_exact_send_with_json_escaping() {
    let dir = tempfile::tempdir().unwrap();
    let file = Fake::users_file(&dir, r#"{"alice":3}"#);
    let transport = MockTransport::new(vec![Fake::active(), Fixture::NewChatItemsSent.resp()]);
    let bridge = Bridge::new(transport.clone(), file);

    let text = "a\"b\nc";
    let message = bridge
        .send("alice", "Alice", ChatRef::Contact(3), text)
        .unwrap();

    let expected_payload = r#"[{"msgContent":{"type":"text","text":"a\"b\nc"}}]"#;
    let expected_cmd = format!("/_send @3 json {expected_payload}");
    let commands = transport.recorded();
    assert_eq!(commands.last(), Some(&expected_cmd));
    assert_eq!(commands.first(), Some(&"/_user 3".to_string()));

    assert_eq!(
        message,
        Message {
            id: 8,
            at: "2026-12-11T10:10:13Z".to_string(),
            mine: true,
            from: String::new(),
            text: "hello bob".to_string(),
        }
    );

    let decoded: Vec<Value> = serde_json::from_str(
        commands
            .last()
            .unwrap()
            .trim_start_matches("/_send @3 json "),
    )
    .unwrap();
    assert_eq!(decoded[0]["msgContent"]["text"], text);
    assert_eq!(decoded[0]["msgContent"]["type"], "text");
}

#[test]
fn chat_ref_rendering_and_kinds() {
    let contact = ChatRef::Contact(3);
    let group = ChatRef::Group(2);
    assert_eq!(contact.render(), "@3");
    assert_eq!(group.render(), "#2");
    assert_eq!(contact.to_string(), "@3");
    assert_eq!(group.to_string(), "#2");
    assert_eq!(ChatRef::Contact(3).render(), "@3");
    assert_eq!(ChatRef::Group(3).render(), "#3");
    assert_eq!(contact.id(), 3);
    assert_eq!(group.id(), 2);
    assert_eq!(contact.kind(), "contact");
    assert_eq!(group.kind(), "group");
    assert_eq!(ChatRef::from_kind("contact", 3).unwrap(), contact);
    assert_eq!(ChatRef::from_kind("group", 2).unwrap(), group);
    assert!(ChatRef::from_kind("other", 3).is_err());
}

#[test]
fn group_name_validation() {
    let dir = tempfile::tempdir().unwrap();
    let transport = MockTransport::new(vec![]);
    let bridge = Bridge::new(transport.clone(), dir.path().join("users.json"));

    let long = "x".repeat(Limit::GroupNameChars.most() + 1);
    let invalid = [
        "",
        long.as_str(),
        "a\nb",
        "a\rb",
        "a\tb",
        "a\0b",
        "a\u{1}b",
        "a\u{7f}b",
        "a\u{85}b",
    ];
    for name in invalid {
        let result = bridge.create_group("alice", "Alice", name);
        assert!(
            matches!(result, Err(Error::Invalid(_))),
            "name {name:?} was not refused"
        );
    }
    assert!(transport.recorded().is_empty(), "nothing was sent");

    Typed("x").group_name().unwrap();
    Typed(&"x".repeat(Limit::GroupNameChars.most()))
        .group_name()
        .unwrap();
    Typed(&long).group_name().unwrap_err();
    Typed("Alice \"The\" \\ Bob").group_name().unwrap();
    Typed("Super duper secure messaging").group_name().unwrap();
    Typed("Žltý kôň ✓").group_name().unwrap();
}

#[test]
fn create_group_creates_and_links_with_json_escaped_name() {
    let dir = tempfile::tempdir().unwrap();
    let file = Fake::users_file(&dir, r#"{"alice":3}"#);
    let transport = MockTransport::new(vec![
        Fake::active(),
        Fixture::GroupCreated.resp(),
        Fake::active(),
        Fixture::GroupLinkCreated.resp(),
    ]);
    let bridge = Bridge::new(transport.clone(), file);

    let name = "Alice \"The\" \\ Bob";
    let (id, link) = bridge.create_group("alice", "Alice", name).unwrap();

    let fixture = Fixture::GroupCreated.resp();
    let group_id = fixture["groupInfo"]["groupId"].as_i64().unwrap();
    assert_eq!(id, group_id);
    let link_fixture = Fixture::GroupLinkCreated.resp();
    let expected_link = link_fixture["groupLink"]["connLinkContact"]["connShortLink"]
        .as_str()
        .unwrap();
    assert_eq!(link, expected_link);

    let payload = serde_json::to_string(&json!({
        "displayName": name,
        "fullName": "",
    }))
    .unwrap();
    let commands = transport.recorded();
    assert_eq!(
        commands,
        vec![
            "/_user 3".to_string(),
            format!("/_group 3 {payload}"),
            "/_user 3".to_string(),
            format!("/_create link #{group_id} member"),
        ]
    );
    let sent_payload = commands[1].trim_start_matches("/_group 3 ");
    let parsed: Value = serde_json::from_str(sent_payload).unwrap();
    assert_eq!(parsed["displayName"], name);
    assert_eq!(parsed["fullName"], "");
}

#[test]
fn create_group_falls_back_to_conn_full_link() {
    let dir = tempfile::tempdir().unwrap();
    let file = Fake::users_file(&dir, r#"{"alice":3}"#);
    let mut link_resp = Fixture::GroupLinkCreated.resp();
    let conn = link_resp
        .get_mut("groupLink")
        .and_then(|l| l.get_mut("connLinkContact"))
        .unwrap();
    let full = conn["connFullLink"].as_str().unwrap().to_string();
    conn["connShortLink"] = json!("");
    let transport = MockTransport::new(vec![
        Fake::active(),
        Fixture::GroupCreated.resp(),
        Fake::active(),
        link_resp,
    ]);
    let bridge = Bridge::new(transport, file);
    let (_id, link) = bridge.create_group("alice", "Alice", "tax talk").unwrap();
    assert_eq!(link, full);
}
