//! Passwords being tried, and a loopback service's address and answer.

use crate::http_answer::HttpAnswer;
use crate::loopback_url::LoginEndpoint;
use crate::password::Secret;

#[test]
fn the_login_url_splits_into_address_and_path() {
    let endpoint = LoginEndpoint::parse("http://127.0.0.1:3000/repos/api/v1").unwrap();
    assert_eq!(*endpoint.addr(), "127.0.0.1:3000");
    assert_eq!(*endpoint.path(), "/repos/api/v1");
    assert_eq!(
        *LoginEndpoint::parse("http://127.0.0.1:80").unwrap().path(),
        "/"
    );
    assert!(LoginEndpoint::parse("https://127.0.0.1:443/x").is_err());
    assert!(LoginEndpoint::parse("http://127.0.0.1/x").is_err());
}

#[test]
fn status_codes_are_read_off_the_first_line() {
    assert_eq!(
        HttpAnswer::status_of(b"HTTP/1.1 200 OK\r\nX: y\r\n\r\n{}"),
        Some(200)
    );
    assert_eq!(
        HttpAnswer::status_of(b"HTTP/1.0 401 Unauthorized\r\n"),
        Some(401)
    );
    assert_eq!(
        HttpAnswer::status_of(b"HTTP/1.1 429 Too Many Requests\r\n"),
        Some(429)
    );
    assert_eq!(HttpAnswer::status_of(b"<html>not http"), None);
    assert_eq!(HttpAnswer::status_of(b""), None);
}

#[test]
fn a_candidate_is_checked_for_shape_only() {
    // Shorter than a new password may be, and without a digit: still a
    // password an older build could have set, so still askable.
    assert!(Secret::tried("short").is_ok());
    assert!(Secret::tried("").is_err());
    assert!(Secret::tried("line\nbreak").is_err());
    assert!(Secret::tried(&"x".repeat(Secret::most_bytes() + 1)).is_err());
}
