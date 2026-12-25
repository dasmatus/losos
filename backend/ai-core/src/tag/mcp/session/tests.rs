use super::*;

#[test]
fn a_session_is_read_and_sent_back_on_one_line() {
    let headers = "HTTP/1.1 200 OK\r\nContent-Type: x\r\nmcp-session-id: s3ss10n\r\n\r\n";
    let id = SessionId::read(headers).unwrap();
    assert_eq!(
        SessionId::header(&id).as_deref(),
        Some("Mcp-Session-Id: s3ss10n")
    );
    assert_eq!(SessionId::read("Mcp-Session-Id:  \r\n"), None);
    for bad in ["", "a\r\nX-Other: b", &"x".repeat(257)] {
        assert_eq!(SessionId::header(bad), None);
    }
}
