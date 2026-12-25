//! Tests of the rooms lososd asks about, makes and speaks in.

use super::*;

#[test]
fn joined_rooms_are_asked_as_the_person() {
    let rig = rig();
    let rooms = rig.chat.joined_rooms("eva").unwrap();
    assert_eq!(
        rooms.into_iter().collect::<Vec<_>>(),
        ["!lobby:mattbox.local"]
    );
    assert_eq!(rig.chat.joined_rooms("matus").unwrap().len(), 2);
    rig.hs.state.lock().unwrap().down = true;
    assert!(rig.chat.joined_rooms("eva").is_err());
    assert!(rig.chat.shared_rooms("matus", "eva").is_err());
    assert!(Chat::off().joined_rooms("eva").is_err());
}

#[test]
fn a_repository_room_is_made_as_its_owner_with_the_git_account_in_it() {
    let r = rig();
    let room = r
        .chat
        .git_room(
            &person("matus", "Matúš", &["losos-admins"]),
            &RepoRoom {
                name: "site".into(),
                url: "https://mattbox.local/repos/notshared/site".into(),
                public: true,
            },
        )
        .unwrap();
    let s = r.hs.state.lock().unwrap();
    let made = &s.events[&room];
    assert!(made["as"]
        .as_str()
        .unwrap()
        .ends_with("user_id=%40matus%3Amattbox.local"));
    assert_eq!(made["body"]["preset"], "public_chat");
    assert_eq!(
        made["body"]["invite"],
        json!(["@losos-repos:mattbox.local"])
    );
    assert_eq!(
        s.accounts.get("losos-repos").map(String::as_str),
        Some("LosOS Repos")
    );
    assert!(s
        .calls
        .iter()
        .any(|c| c.starts_with("POST /_matrix/client/v3/rooms/")
            && c.ends_with("/join?user_id=%40losos-repos%3Amattbox.local")));
    drop(s);

    r.chat
        .git_notice(
            &room,
            &Notice {
                text: "hello".into(),
                html: "<b>hello</b>".into(),
            },
        )
        .unwrap();
    let s = r.hs.state.lock().unwrap();
    let sent = s
        .events
        .iter()
        .find(|(k, _)| k.starts_with("sent"))
        .map(|(_, v)| v)
        .expect("a notice");
    assert_eq!(sent["body"]["msgtype"], "m.notice");
    assert!(sent["path"]
        .as_str()
        .unwrap()
        .ends_with("user_id=%40losos-repos%3Amattbox.local"));
}

#[test]
fn an_agent_edit_replaces_the_message_it_names() {
    let r = rig();
    r.chat
        .agent_edit(
            "!room1:mattbox.local",
            "losos-repos",
            "LosOS Repos",
            "$line",
            "hello",
        )
        .unwrap();
    let s = r.hs.state.lock().unwrap();
    let sent = s
        .events
        .iter()
        .find(|(k, _)| k.starts_with("sent"))
        .map(|(_, v)| v)
        .expect("an edit");
    // A client that does not understand replacement shows the `* `
    // fallback; the chat reads `m.new_content`.
    assert_eq!(sent["body"]["body"], "* hello");
    assert_eq!(sent["body"]["m.new_content"]["body"], "hello");
    assert_eq!(
        sent["body"]["m.relates_to"],
        json!({ "rel_type": "m.replace", "event_id": "$line" })
    );
}

#[test]
fn an_agent_message_carries_completed_tool_calls() {
    let r = rig();
    let calls = vec![AgentToolCall {
        id: "call-1".into(),
        name: "search_cloud".into(),
        arguments: r#"{"path":"Documents/Holiday","query":"ferry"}"#.into(),
    }];
    r.chat
        .agent_message_thinking(
            "!room1:mattbox.local",
            "tag-losos-tag",
            "LosOS Tag",
            "answer",
            "looked it up",
            &calls,
        )
        .unwrap();
    let s = r.hs.state.lock().unwrap();
    let sent = s
        .events
        .iter()
        .find(|(k, _)| k.starts_with("sent"))
        .map(|(_, v)| v)
        .expect("a notice");
    assert_eq!(sent["body"]["body"], "answer");
    assert_eq!(sent["body"]["org.losos.thinking"], "looked it up");
    assert_eq!(
        sent["body"]["org.losos.tool_calls"],
        json!([{
            "id": "call-1",
            "name": "search_cloud",
            "arguments": r#"{"path":"Documents/Holiday","query":"ferry"}"#
        }])
    );
}
