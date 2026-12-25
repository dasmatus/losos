use super::super::scripted::Scripted;
use super::{json, Service};

#[test]
fn an_event_goes_once_as_the_account_that_says_it() {
    let hs = Scripted::always(json!({ "event_id": "$sent" }));
    let content = json!({ "body": "hello" });
    let kind = ("m.room.message", "losos-repos-1-2");
    let sent = hs.service().send("!r:b", kind, "@bot:b", &content);
    assert_eq!(sent.unwrap().as_deref(), Some("$sent"));
    let call = hs.last();
    assert_eq!((call.method().as_str(), call.body()), ("PUT", &content));
    assert_eq!(
        *call.path(),
        "/_matrix/client/v3/rooms/%21r%3Ab/send/m.room.message/losos-repos-1-2?user_id=%40bot%3Ab"
    );
    assert!(Service::event_id(None).is_err());
}

#[test]
fn a_redaction_is_the_sender_s_and_the_same_one_twice() {
    let hs = Scripted::always(json!({}));
    let done = hs.service().redact("!r:b", "$ev", "@eva:b", "rude");
    assert!(done.is_ok());
    let call = hs.last();
    assert_eq!(*call.body(), json!({ "reason": "rude" }));
    assert_eq!(
        *call.path(),
        "/_matrix/client/v3/rooms/%21r%3Ab/redact/%24ev/losos-moderation-24ev?user_id=%40eva%3Ab"
    );
}
