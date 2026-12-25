use super::*;
use serde_json::json;

fn message(content: &Value) -> Value {
    json!({ "type": "m.room.message", "event_id": "$1", "sender": "@eva:box.local", "content": content })
}

fn question(body: &str) -> String {
    Heard::read(&message(&json!({ "msgtype": "m.text", "body": body })))
        .expect("a text message")
        .question(&State::seeded())
}

#[test]
fn the_names_every_matrix_app_sends_are_read() {
    let heard = Heard::read(&message(&json!({
        "msgtype": "m.text",
        "body": "Scribe: when is the freeze?",
        "m.mentions": { "user_ids": ["@tag-scribe:box.local"] },
    })))
    .unwrap();
    assert_eq!(heard.named, ["@tag-scribe:box.local"]);
}

#[test]
fn notices_edits_and_encrypted_messages_are_not_heard() {
    let notice = json!({ "msgtype": "m.notice", "body": "is thinking" });
    assert_eq!(Heard::read(&message(&notice)), None);
    let edit = json!({
        "msgtype": "m.text", "body": "* @losos again",
        "m.relates_to": { "rel_type": "m.replace", "event_id": "$0" },
    });
    assert_eq!(Heard::read(&message(&edit)), None);
    let sealed = json!({ "type": "m.room.encrypted", "event_id": "$1", "sender": "@eva:box.local", "content": {} });
    assert_eq!(Heard::read(&sealed), None);
}

#[test]
fn a_question_on_the_handles_own_line_is_kept() {
    assert_eq!(question("@LosOS which ferry?"), "which ferry?");
    assert_eq!(
        question("@tag-losos-tag:box.local which ferry?\nThe late one?"),
        "which ferry?\nThe late one?"
    );
    assert_eq!(question("@eva said Friday"), "@eva said Friday");
    assert_eq!(question("@LosOS"), "@LosOS");
}
