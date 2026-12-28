//! What a request at the backup door may ask, and what of the answer goes
//! back.

use axum::http::{header, HeaderMap};
use base64::Engine as _;

/// The checks on one request.
pub(super) struct Asked;

impl Asked {
    /// The secret a request signs in to `order`'s door with; `None` when it
    /// names another order, or `order` is not the shape the market mints.
    pub(super) fn secret(headers: &HeaderMap, order: &str) -> Option<String> {
        let (user, secret) = Self::basic_auth(headers)?;
        (user == order && Self::is_order(order) && !secret.is_empty()).then_some(secret)
    }

    /// The user name and password of an `Authorization: Basic` header.
    fn basic_auth(headers: &HeaderMap) -> Option<(String, String)> {
        let raw = headers.get(header::AUTHORIZATION)?.to_str().ok()?;
        let encoded = raw.strip_prefix("Basic ")?.trim();
        let decoded = base64::engine::general_purpose::STANDARD.decode(encoded);
        let text = String::from_utf8(decoded.ok()?).ok()?;
        let (user, secret) = text.split_once(':')?;
        Some((user.to_string(), secret.to_string()))
    }

    /// `ord_` and lowercase hex.
    pub(super) fn is_order(id: &str) -> bool {
        let hex = |byte: u8| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte);
        id.strip_prefix("ord_")
            .is_some_and(|rest| (1..=48).contains(&rest.len()) && rest.bytes().all(hex))
    }

    /// A path inside a restic repository: `config`, or a folder and a file in
    /// it, the data folder with one level of two-hex subfolders. Anything
    /// else is not restic, and never reaches the server.
    pub(super) fn is_repo_path(path: &str) -> bool {
        let parts: Vec<&str> = path.trim_end_matches('/').split('/').collect();
        let hex = |name: &str| {
            (1..=64).contains(&name.len()) && name.bytes().all(|byte| byte.is_ascii_hexdigit())
        };
        match parts.as_slice() {
            ["" | "config" | "data" | "keys" | "locks" | "snapshots" | "index"] => true,
            ["data" | "keys" | "locks" | "snapshots" | "index", file] => hex(file),
            ["data", sub, file] => sub.len() == 2 && hex(sub) && hex(file),
            _ => false,
        }
    }

    /// The door key of a secret: its SHA-256 in lowercase hex.
    pub(super) fn key_of(secret: &str) -> String {
        let digest = ring::digest::digest(&ring::digest::SHA256, secret.as_bytes());
        crate::identity::to_hex(digest.as_ref())
    }

    /// The headers of the server's answer the door passes on. A HEAD answer
    /// keeps its length, which is how restic learns a file's size: without
    /// it an empty body reads as a zero-byte `config`, and restic calls the
    /// repository invalid.
    pub(super) fn answer_headers(head: bool, from: &HeaderMap) -> HeaderMap {
        let length = head.then_some(header::CONTENT_LENGTH);
        let kept = [
            header::CONTENT_TYPE,
            header::CONTENT_RANGE,
            header::ACCEPT_RANGES,
        ];
        let kept = kept.into_iter().chain(length);
        kept.filter_map(|name| Some((name.clone(), from.get(&name)?.clone())))
            .collect()
    }
}
