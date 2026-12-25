//! Small helpers the cloud's modules share.

use crate::cloud::convert::Signed;
use losos_cloud_core::util::{Hex, Href, Stamp, Token};
use ring::rand::SecureRandom;

/// `n` random characters from `[A-Za-z0-9]`.
pub(crate) fn random_token(n: usize) -> String {
    let rng = ring::rand::SystemRandom::new();
    let mut token = Token::new(n);
    let mut buf = [0u8; 64];
    while !token.is_full() {
        rng.fill(&mut buf).expect("the system's random source");
        token.feed(&buf);
    }
    token.finish()
}

pub(crate) fn sha1_hex(bytes: &[u8]) -> String {
    hex(ring::digest::digest(&ring::digest::SHA1_FOR_LEGACY_USE_ONLY, bytes).as_ref())
}

pub(crate) fn sha256_hex(bytes: &[u8]) -> String {
    hex(ring::digest::digest(&ring::digest::SHA256, bytes).as_ref())
}

pub(crate) fn hex(bytes: &[u8]) -> String {
    Hex::text(bytes)
}

/// The date format of `getlastmodified` and `Last-Modified`.
pub(crate) fn http_date(secs: i64) -> String {
    Stamp(secs).http()
}

/// `1994-11-06T08:49:37Z`, for `creationdate`.
pub(crate) fn iso_date(secs: i64) -> String {
    Stamp(secs).iso()
}

pub(crate) fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs().signed())
}

/// Escape text for an XML element or attribute.
pub(crate) fn xml_escape(s: &str) -> String {
    losos_cloud_core::xml::Markup::escape(s)
}

/// Percent-encode a path for an `href`, segment by segment, `/` kept.
#[must_use]
pub fn encode_path(path: &str) -> String {
    Href::encode(path)
}

#[must_use]
pub fn decode_path(path: &str) -> Option<String> {
    Href::decode(path)
}

#[cfg(test)]
mod tests {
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
}
