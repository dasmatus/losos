//! Paths in LosOS Cloud's `WebDAV` tree, percent-encoded and back.

use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};
use core::fmt::Write as _;

/// One path as LosOS Cloud's `WebDAV` writes it.
#[derive(Debug, Clone, Copy)]
pub struct DavPath;

impl DavPath {
    /// `/remote.php/dav/files/<user>/<path>/`, each part percent-encoded.
    #[must_use]
    pub fn file(user: &str, path: &str) -> String {
        let mut out = format!("/remote.php/dav/files/{}", Self::encode(user));
        for part in path.split('/').filter(|part| !part.is_empty()) {
            out.push('/');
            out.push_str(&Self::encode(part));
        }
        out.push('/');
        out
    }

    /// `user`'s `CardDAV` home, the folder their address books are in.
    pub(super) fn books(user: &str) -> String {
        format!("/remote.php/dav/addressbooks/users/{}/", Self::encode(user))
    }

    fn encode(part: &str) -> String {
        let mut out = String::new();
        for byte in part.bytes() {
            if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
                out.push(char::from(byte));
            } else {
                let _ = write!(out, "%{byte:02X}");
            }
        }
        out
    }

    /// Undo percent-encoding; a `%` with no two hex digits after it stays.
    pub(super) fn decode(text: &str) -> String {
        let bytes = text.as_bytes();
        let mut out = Vec::with_capacity(bytes.len());
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i] == b'%' && i + 2 < bytes.len() {
                let hex = core::str::from_utf8(&bytes[i + 1..i + 3]).ok();
                if let Some(byte) = hex.and_then(|pair| u8::from_str_radix(pair, 16).ok()) {
                    out.push(byte);
                    i += 3;
                    continue;
                }
            }
            out.push(bytes[i]);
            i += 1;
        }
        String::from_utf8_lossy(&out).to_string()
    }
}
