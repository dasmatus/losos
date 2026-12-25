use super::Answer;
use alloc::string::ToString;

#[test]
fn a_socket_s_answer_has_a_head_and_a_body() {
    let raw = b"HTTP/1.1 200 OK\r\nA: b\r\n\r\nbody\r\n\r\nmore";
    let answer = Answer::of_http(raw.to_vec()).unwrap();
    assert_eq!(answer.code, 200);
    assert_eq!(answer.body, b"body\r\n\r\nmore");
    let refused = |raw: &[u8]| Answer::of_http(raw.to_vec()).unwrap_err();
    assert_eq!(refused(b"HTTP/1.1 200 OK\r\n"), "no end of headers");
    assert_eq!(refused(b"HTTP/1.1\r\n\r\n"), "no status");
    assert_eq!(refused(b"\r\n\r\n"), "no status");
    assert_eq!(
        refused(b"HTTP/1.1 many\r\n\r\n"),
        "invalid digit found in string"
    );
}

#[test]
fn a_refusal_carries_the_start_of_the_edge_s_words() {
    let answer = Answer {
        code: 413,
        body: "\u{e9}".repeat(400).into_bytes(),
    };
    assert_eq!(
        answer.refusal("/ci/submit"),
        "the edge answered 413 to /ci/submit: ".to_string() + &"\u{e9}".repeat(300)
    );
}
