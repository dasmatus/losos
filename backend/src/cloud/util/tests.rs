use super::*;

#[test]
fn tokens_have_the_asked_length_and_alphabet() {
    let t = random_token(72);
    assert_eq!(t.len(), 72);
    assert!(t.chars().all(|c| c.is_ascii_alphanumeric()));
    assert_ne!(random_token(32), random_token(32));
}

#[test]
fn a_time_past_year_9999_does_not_panic() {
    assert_eq!(http_date(i64::MAX), "Fri, 31 Dec 9999 23:59:59 GMT");
    assert_eq!(
        http_date(99_999_999_999_999_999),
        "Fri, 31 Dec 9999 23:59:59 GMT"
    );
    assert_eq!(http_date(-5), "Thu, 01 Jan 1970 00:00:00 GMT");
}

#[test]
fn digests_and_dates() {
    assert_eq!(sha1_hex(b"abc"), "a9993e364706816aba3e25717850c26c9cd0d89d");
    assert_eq!(http_date(784_111_777), "Sun, 06 Nov 1994 08:49:37 GMT");
    assert_eq!(iso_date(784_111_777), "1994-11-06T08:49:37Z");
}

#[test]
fn paths_round_trip_through_hrefs() {
    let p = "Photos/Holiday 2026/čaj & co.jpg";
    let e = encode_path(p);
    assert!(!e.contains(' '));
    assert!(e.contains('/'));
    assert_eq!(decode_path(&e).unwrap(), p);
    assert_eq!(xml_escape("a<b&\"c\u{1}"), "a&lt;b&amp;&quot;c");
}
