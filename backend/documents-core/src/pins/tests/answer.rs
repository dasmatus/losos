//! Taking an HTTP answer apart.

use crate::pins::CloudAnswer;

#[test]
fn chunked_and_plain_bodies_both_read() {
    let plain = b"HTTP/1.1 207 Multi-Status\r\nContent-Length: 2\r\n\r\nok";
    assert_eq!(CloudAnswer::split(plain), Some((207, b"ok".to_vec())));
    let chunked =
            b"HTTP/1.1 207 Multi-Status\r\nTransfer-Encoding: chunked\r\n\r\n4\r\nWiki\r\n5;x=y\r\npedia\r\n0\r\n\r\n";
    assert_eq!(
        CloudAnswer::split(chunked),
        Some((207, b"Wikipedia".to_vec()))
    );
    assert_eq!(CloudAnswer::split(b"garbage"), None);
}

#[test]
fn the_status_line_reads_like_sign_ins() {
    for (raw, status) in [
        (&b"HTTP/1.1 200 OK\r\nX: y\r\n\r\n{}"[..], Some(200)),
        (b"HTTP/1.0 401 Unauthorized\r\n", Some(401)),
        (b"HTTP/1.1 429 Too Many Requests\r\n", Some(429)),
        (b"HTTP/1.1 204\r\n", Some(204)),
        (b"HTTP/2 200\r\n", None),
        (b"<html>not http", None),
        (b"", None),
    ] {
        assert_eq!(CloudAnswer::status(raw), status);
    }
}

#[test]
fn a_chunk_cut_short_is_no_answer() {
    let head = b"HTTP/1.1 207 X\r\nTransfer-Encoding: chunked\r\n\r\n";
    for body in [&b"9\r\nWiki\r\n0\r\n\r\n"[..], b"4\r\nWiki", b"zz\r\n"] {
        assert_eq!(CloudAnswer::split(&[&head[..], body].concat()), None);
    }
}
