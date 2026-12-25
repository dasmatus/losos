use super::super::scripted::Scripted;
use super::json;

#[test]
fn a_document_s_room_is_encrypted_and_never_invites_its_owner() {
    let hs = Scripted::always(json!({ "room_id": "!r" }));
    let invite = ["@eva:b".into(), "@matus:b".into()];
    let room = hs
        .service()
        .office_room("@matus:b", "@bot:b", ("Plan", "a document"), &invite);
    assert_eq!(room.unwrap(), "!r");
    let made = hs.first();
    assert_eq!(made.body()["invite"], json!(["@bot:b", "@eva:b"]));
    assert_eq!(made.body()["initial_state"][0]["type"], "m.room.encryption");
}

#[test]
fn a_member_who_is_already_there_needs_no_second_invite() {
    let there = Scripted::refusing(403, "M_FORBIDDEN");
    let service = there.service();
    assert!(service.office_member("!r", "@m:b", "@e:b", false).is_ok());
    assert!(there.last().path().contains("/invite?user_id="));
    assert!(service.office_member("!r", "@m:b", "@e:b", true).is_ok());
    assert!(there.last().path().contains("/kick?user_id="));
    let broken = Scripted::refusing(500, "M_UNKNOWN");
    let refused = broken.service().office_member("!r", "@m:b", "@e:b", false);
    assert!(refused.is_err());
}

#[test]
fn members_are_those_joined_or_invited() {
    let member = |id: &str, membership: &str| json!({ "state_key": id, "content": { "membership": membership } });
    let hs = Scripted::always(json!({ "chunk": [
        member("@eva:b", "join"), member("@jan:b", "leave"),
        member("@ada:b", "invite"), json!({ "content": {} }),
    ] }));
    let members = hs.service().office_members("!r", "@m:b").unwrap();
    assert!(members.iter().eq(["@ada:b", "@eva:b"]));
}
