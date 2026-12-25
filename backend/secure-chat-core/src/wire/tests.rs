use super::*;

#[test]
fn only_our_own_answer_is_taken() {
    let frame = Frame("losos-1-0".into());
    assert_eq!(
        frame.request("/users").unwrap(),
        r#"{"corrId":"losos-1-0","cmd":"/users"}"#
    );
    let ours = r#"{"corrId":"losos-1-0","resp":{"type":"cmdOk"}}"#;
    assert_eq!(
        frame.answer(ours).unwrap(),
        Some(json!({ "type": "cmdOk" }))
    );
    let event = r#"{"resp":{"type":"newChatItems"}}"#;
    assert_eq!(frame.answer(event).unwrap(), None);
    let other = r#"{"corrId":"losos-1-1"}"#;
    assert_eq!(frame.answer(other).unwrap(), None);
    assert!(frame.answer(r#"{"corrId":"losos-1-0"}"#).is_err());
    assert!(frame.answer("not JSON").is_err());
}

#[test]
fn only_a_number_on_loopback_is_an_address() {
    assert!(Loopback::parse("127.0.0.1:5225").is_some());
    assert!(Loopback::parse("[::1]:5225").is_some());
    assert!(Loopback::parse("localhost:5225").is_none());
    assert!(Loopback::parse("192.0.2.1:5225").is_none());
    let named = Loopback::parse("ws://127.0.0.1:5225").unwrap();
    assert!(named.ip().is_loopback());
}
