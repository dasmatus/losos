use super::*;

#[test]
fn chats_returns_contacts_and_groups_from_fixtures() {
    let dir = tempfile::tempdir().unwrap();
    let file = Fake::users_file(&dir, r#"{"alice":3}"#);
    let transport = MockTransport::new(vec![
        Fake::active(),
        Fixture::ContactsList.resp(),
        Fake::active(),
        Fixture::GroupsList.resp(),
    ]);
    let bridge = Bridge::new(transport.clone(), file);
    let chats = bridge.chats("alice", "Alice").unwrap();

    let contacts = chats.iter().filter(|c| c.kind == "contact").count();
    let groups = chats.iter().filter(|c| c.kind == "group").count();
    assert_eq!(contacts, 1, "{chats:?}");
    assert_eq!(groups, 2, "{chats:?}");
    assert_eq!(chats.len(), 3);

    let contact = chats.iter().find(|c| c.kind == "contact").unwrap();
    assert_eq!(
        contact,
        &Chat {
            kind: "contact".into(),
            id: 3,
            name: "bob".into(),
            ready: true,
        }
    );
    let group = chats
        .iter()
        .find(|c| c.kind == "group" && c.id == 1)
        .unwrap();
    assert_eq!(
        group,
        &Chat {
            kind: "group".into(),
            id: 1,
            name: "tax talk".into(),
            ready: true,
        }
    );
    let second = chats
        .iter()
        .find(|c| c.kind == "group" && c.id == 2)
        .unwrap();
    assert!(second.ready);
    assert_eq!(second.name, "tax talk");

    let commands = transport.recorded();
    assert_eq!(
        commands,
        vec!["/_user 3", "/_contacts 3", "/_user 3", "/_groups 3",]
    );
}

#[test]
fn group_member_status_determines_readiness() {
    let resp = json!({
        "type": "groupsList",
        "groups": [
            { "groupId": 1, "groupProfile": { "displayName": "a" }, "membership": { "memberStatus": "connected" } },
            { "groupId": 2, "groupProfile": { "displayName": "b" }, "membership": { "memberStatus": "creator" } },
            { "groupId": 3, "groupProfile": { "displayName": "c" }, "membership": { "memberStatus": "invited" } },
            { "groupId": 4, "groupProfile": { "displayName": "d" }, "membership": { "memberStatus": "accepted" } },
            { "groupId": 5, "groupProfile": { "displayName": "e" }, "membership": { "memberStatus": "left" } },
            { "groupId": 6, "groupProfile": { "displayName": "f" } },
        ],
    });
    let chats = Reply(&resp).groups().unwrap();
    let ready: Vec<i64> = chats.iter().filter(|c| c.ready).map(|c| c.id).collect();
    assert_eq!(ready, vec![1, 2]);
}

#[test]
fn group_messages_parsed_from_api_chat_group_exactly_one() {
    let dir = tempfile::tempdir().unwrap();
    let file = Fake::users_file(&dir, r#"{"alice":3}"#);
    let transport = MockTransport::new(vec![Fake::active(), Fixture::ApiChatGroup.resp()]);
    let bridge = Bridge::new(transport.clone(), file);
    let messages = bridge
        .messages("alice", "Alice", ChatRef::Group(1), None)
        .unwrap();
    assert_eq!(messages.len(), 1, "{messages:?}");
    let hello = &messages[0];
    assert_eq!(hello.text, "hello group");
    assert!(!hello.mine);
    assert_eq!(hello.from, "alice");
    assert_eq!(hello.id, 21);
    assert_eq!(hello.at, "2026-12-11T10:19:56Z");
    assert_eq!(
        transport.recorded().last().unwrap(),
        "/_get chat #1 count=100"
    );
}

#[test]
fn group_messages_from_falls_back_to_local_display_name_and_mine_is_empty() {
    let item = json!({
        "chatDir": { "type": "groupRcv", "groupMember": { "localDisplayName": "bob_1", "memberProfile": {} } },
        "meta": { "itemId": 5, "itemTs": "2026-12-11T10:19:56Z" },
        "content": { "type": "rcvMsgContent", "msgContent": { "type": "text", "text": "x" } },
    });
    let m = Reply(&item).message().unwrap();
    assert_eq!(m.from, "bob_1");
    assert!(!m.mine);

    let item = json!({
        "chatDir": { "type": "groupRcv", "groupMember": { "localDisplayName": "bob_1" } },
        "meta": { "itemId": 5, "itemTs": "2026-12-11T10:19:56Z" },
        "content": { "type": "rcvMsgContent", "msgContent": { "type": "text", "text": "x" } },
    });
    let m = Reply(&item).message().unwrap();
    assert_eq!(m.from, "bob_1");

    let item = json!({
        "chatDir": { "type": "groupSnd" },
        "meta": { "itemId": 5, "itemTs": "2026-12-11T10:19:56Z" },
        "content": { "type": "sndMsgContent", "msgContent": { "type": "text", "text": "x" } },
    });
    let m = Reply(&item).message().unwrap();
    assert!(m.mine);
    assert_eq!(m.from, "");
}

#[test]
fn only_snd_rcv_msg_content_text_items_are_messages() {
    let base_meta = json!({ "itemId": 5, "itemTs": "2026-12-11T10:19:56Z", "itemText": "x" });
    // content type not message content
    let item = json!({
        "chatDir": { "type": "groupRcv", "groupMember": {} },
        "meta": base_meta,
        "content": { "type": "rcvGroupFeature" },
    });
    assert!(Reply(&item).message().is_none());
    // message content but not text
    let item = json!({
        "chatDir": { "type": "groupRcv", "groupMember": {} },
        "meta": base_meta,
        "content": { "type": "rcvMsgContent", "msgContent": { "type": "image" } },
    });
    assert!(Reply(&item).message().is_none());
    // sndMsgContent but msgContent type image
    let item = json!({
        "chatDir": { "type": "groupSnd" },
        "meta": base_meta,
        "content": { "type": "sndMsgContent", "msgContent": { "type": "image" } },
    });
    assert!(Reply(&item).message().is_none());
}

#[test]
fn send_to_group_builds_exact_send_with_json_escaping() {
    let dir = tempfile::tempdir().unwrap();
    let file = Fake::users_file(&dir, r#"{"alice":3}"#);
    let transport = MockTransport::new(vec![Fake::active(), Fixture::NewChatItemsGroupSent.resp()]);
    let bridge = Bridge::new(transport.clone(), file);

    let text = "a\"b\nc";
    let message = bridge
        .send("alice", "Alice", ChatRef::Group(2), text)
        .unwrap();

    let expected_payload = r#"[{"msgContent":{"type":"text","text":"a\"b\nc"}}]"#;
    let expected_cmd = format!("/_send #2 json {expected_payload}");
    let commands = transport.recorded();
    assert_eq!(commands.last(), Some(&expected_cmd));
    assert_eq!(commands.first(), Some(&"/_user 3".to_string()));

    assert!(message.mine);
    assert_eq!(message.from, "");
    assert_eq!(message.id, 38);
    assert_eq!(message.at, "2026-12-11T10:23:23Z");
}
