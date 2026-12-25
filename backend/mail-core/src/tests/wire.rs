//! Requests and answers as bytes.

use crate::{Request, Response};
use base64::{engine::general_purpose::STANDARD, Engine as _};
use std::{format, string::String};

#[test]
fn base64_is_the_standard_alphabet_with_padding() {
    assert_eq!(STANDARD.encode(b""), "");
    assert_eq!(STANDARD.encode(b"f"), "Zg==");
    assert_eq!(STANDARD.encode(b"fo"), "Zm8=");
    assert_eq!(STANDARD.encode(b"foo"), "Zm9v");
    assert_eq!(STANDARD.encode(b"matus%losos:pw"), "bWF0dXMlbG9zb3M6cHc=");
}

#[test]
fn the_secret_rides_in_a_header_and_the_body_is_counted() {
    let req = Request::build()
        .method("POST")
        .path("/jmap/".into())
        .user("eva%losos".into())
        .secret("pw".into())
        .body(Some(b"{}".to_vec()))
        .content_type(None)
        .done();
    let text = String::from_utf8(req.to_bytes("127.0.0.1:8089")).unwrap();
    assert!(text.starts_with("POST /jmap/ HTTP/1.0\r\n"));
    assert!(text.contains(&format!(
        "Authorization: Basic {}\r\n",
        STANDARD.encode(b"eva%losos:pw")
    )));
    assert!(text.contains("Content-Length: 2\r\n"));
    assert!(text.ends_with("\r\n\r\n{}"));
    assert!(!text.contains("pw\r\n"));
}

#[test]
fn an_answer_is_split_into_status_type_and_bytes() {
    let raw = b"HTTP/1.1 200 OK\r\nContent-Type: image/png\r\ncontent-length: 3\r\n\r\n\x89PN";
    let resp = Response::parse(raw).unwrap();
    assert_eq!(resp.status(), 200);
    assert_eq!(*resp.content_type(), "image/png");
    assert_eq!(*resp.body(), b"\x89PN");
    assert!(Response::parse(b"garbage").is_none());
}
