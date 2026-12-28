use super::*;
use crate::tag::post_json::fake_http::FakeHttp;
use crate::tag::post_json::tests::arguments;
use serde_json::json;

#[test]
fn neither_the_message_nor_the_session_is_an_argument() {
    let server = FakeHttp::holding("{}");
    let url = server.url();
    let message = json!({ "id": 2, "params": { "arguments": { "text": "the tax letter" } } });
    let headers = Headers::with(Some("s3ss10n")).unwrap();
    let post = HttpServer::new(&url).post(&message, &headers);
    let mut child = post.unwrap().start().unwrap();
    let request = server.next();
    let shown = arguments(&child);
    assert!(shown.contains("--resolve"), "{shown}");
    assert!(!shown.contains("s3ss10n"), "{shown}");
    assert!(!shown.contains("tax letter"), "{shown}");
    assert!(request.contains("Mcp-Session-Id: s3ss10n"), "{request}");
    assert!(request.contains("the tax letter"), "{request}");
    PostJson::stop(&mut child);
}

#[test]
fn a_plain_and_a_streamed_answer_are_read() {
    for body in [
        r#"{"id":2,"result":{"ok":true}}"#,
        "event: message\ndata: {\"id\":1,\"result\":{}}\ndata: {\"id\":2,\"result\":{\"ok\":true}}\n",
    ] {
        let server = FakeHttp::answering(body);
        let answer = HttpServer::new(&server.url()).request(&json!({ "id": 2 }), None);
        assert_eq!(answer, Ok((json!({ "ok": true }), None)), "{body}");
        assert!(!server.next().to_lowercase().contains("mcp-session-id"));
    }
}

#[test]
fn a_session_with_a_line_break_is_not_sent() {
    let headers = Headers::with(Some("a\r\nX-Other: b")).unwrap();
    assert_eq!(std::fs::read(headers.sent.path()).unwrap(), b"");
}
