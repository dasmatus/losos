use super::super::scripted::Scripted;
use super::json;

#[test]
fn a_sync_goes_on_where_the_last_one_stopped() {
    let hs = Scripted::always(json!({ "next_batch": "s2", "rooms": {} }));
    let (next, body) = hs.service().assistant_sync("tag-a", Some("s 1")).unwrap();
    assert_eq!((next.as_str(), &body["rooms"]), ("s2", &json!({})));
    let path = hs.last().into_path();
    assert!(path.ends_with("&since=s%201&user_id=%40tag-a%3Amattbox.local"));
    let silent = Scripted::always(json!({}));
    assert!(silent.service().assistant_sync("tag-a", None).is_err());
    assert!(!silent.last().path().contains("&since="));
}

#[test]
fn an_assistant_leaves_as_itself() {
    let hs = Scripted::always(json!({}));
    hs.service()
        .assistant_leave("tag-a", "!r:b", "encrypted")
        .unwrap();
    let sent = hs.last();
    assert_eq!(*sent.body(), json!({ "reason": "encrypted" }));
    assert_eq!(
        *sent.path(),
        "/_matrix/client/v3/rooms/%21r%3Ab/leave?user_id=%40tag-a%3Amattbox.local"
    );
}
