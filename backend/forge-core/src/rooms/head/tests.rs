use super::*;

#[test]
fn a_head_is_read_to_its_empty_line() {
    let mut head = EventHead::default();
    assert_eq!(head.line("POST /events HTTP/1.1\r\n"), HeadStep::More);
    assert_eq!(head.line("Host: localhost\r\n"), HeadStep::More);
    assert_eq!(head.line("content-length : 12\r\n"), HeadStep::More);
    assert_eq!(head.line("\r\n"), HeadStep::Body);
    assert_eq!(head.body_length(), Some(12));
}

#[test]
fn another_request_and_a_large_body_are_refused() {
    let mut head = EventHead::default();
    assert_eq!(head.line("GET /events HTTP/1.1\r\n"), HeadStep::NotFound);
    for (length, taken) in [("65536", true), ("65537", false), ("many", false)] {
        let mut head = EventHead::default();
        head.line("POST /events HTTP/1.1");
        head.line(&alloc::format!("Content-Length: {length}"));
        assert_eq!(head.body_length().is_some(), taken, "{length}");
    }
    assert_eq!(EventHead::default().body_length(), None);
}
