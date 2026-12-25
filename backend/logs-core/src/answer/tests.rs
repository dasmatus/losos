use super::*;

#[test]
fn answers_are_read() {
    assert_eq!(
        Answer::read(b"HTTP/1.0 200 OK\r\ncontent-type: application/json\r\n\r\n{\"a\":1}"),
        Answer::Json(serde_json::json!({"a": 1}))
    );
    assert_eq!(
        Answer::read(b"HTTP/1.1 401 Unauthorized\r\n\r\n"),
        Answer::Status(401)
    );
    assert_eq!(Answer::read(b"garbage"), Answer::Down);
}

#[test]
fn json_cut_short_is_only_a_status() {
    let cut = b"HTTP/1.0 200 OK\r\n\r\n{\"a\":";
    assert_eq!(Answer::read(cut), Answer::Status(200));
}

#[test]
fn what_is_not_an_http_1_status_line_is_no_answer() {
    assert_eq!(Answer::read(b"SSH-2.0-x 200\r\n\r\n{}"), Answer::Down);
    assert_eq!(Answer::read(b"HTTP/1.0 fine\r\n\r\n{}"), Answer::Down);
    assert_eq!(Answer::read(b""), Answer::Down);
}
