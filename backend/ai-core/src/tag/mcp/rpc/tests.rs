use super::*;

#[test]
fn a_plain_and_a_streamed_answer_are_read() {
    let call = Rpc::call("tools/list", &json!({}));
    for text in [
        r#"{"id":2,"result":{"ok":true}}"#,
        "event: message\ndata: {\"id\":1,\"result\":{}}\ndata: {\"id\":2,\"result\":{\"ok\":true}}\n",
    ] {
        let answer = Rpc::matching(text, &call).unwrap();
        assert!(Rpc::answers(&answer, &call));
        assert_eq!(Rpc::result(&answer, "?"), Ok(json!({ "ok": true })));
    }
    assert_eq!(Rpc::matching("{\"id\":1}", &call), None);
}

#[test]
fn a_refusal_and_a_silence_are_told_apart() {
    let refused = json!({ "id": 2, "error": { "code": 1 } });
    assert_eq!(
        Rpc::result(&refused, "nothing"),
        Err("the MCP refused the call: {\"code\":1}".into())
    );
    assert_eq!(Rpc::result(&json!({}), "nothing"), Err("nothing".into()));
    // A notification answers no call, even one without an id.
    let notice = json!({ "method": "notifications/progress" });
    assert!(!Rpc::answers(&notice, &Rpc::initialized()));
}
