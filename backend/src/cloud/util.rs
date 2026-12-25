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
    Stamp::new(secs).http()
}

/// `1994-11-06T08:49:37Z`, for `creationdate`.
pub(crate) fn iso_date(secs: i64) -> String {
    Stamp::new(secs).iso()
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
mod tests;
