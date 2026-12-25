use super::*;

#[test]
fn shapes_serialise() {
    let contact = Contact {
        id: 3,
        name: "bob".into(),
        ready: true,
    };
    assert_eq!(
        serde_json::to_value(contact).unwrap(),
        json!({ "id": 3, "name": "bob", "ready": true })
    );
    let message = Message {
        id: 8,
        at: "2026-12-11T10:10:13Z".into(),
        mine: false,
        from: "alice".into(),
        text: "hello bob".into(),
    };
    assert_eq!(
        serde_json::to_value(message).unwrap(),
        json!({
            "id": 8,
            "at": "2026-12-11T10:10:13Z",
            "mine": false,
            "from": "alice",
            "text": "hello bob",
        })
    );
    let chat = Chat {
        kind: "group".into(),
        id: 2,
        name: "tax talk".into(),
        ready: true,
    };
    assert_eq!(
        serde_json::to_value(chat).unwrap(),
        json!({ "kind": "group", "id": 2, "name": "tax talk", "ready": true })
    );
}
