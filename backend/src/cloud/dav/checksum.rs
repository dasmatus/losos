//! The checksum a client sends with its upload.

use super::header_str;
use actix_web::HttpRequest;

/// The checksum a client sends with its upload.
pub(super) struct Checksum;

impl Checksum {
    /// `SHA1:<hex>` from `OC-Checksum`, the only kind checked; other kinds are
    /// kept as sent.
    pub(super) fn client_checksum(req: &HttpRequest) -> Option<String> {
        let v = header_str(req, "oc-checksum")?.trim();
        let (kind, value) = v.split_once(':')?;
        if value.is_empty() {
            return None;
        }
        Some(format!(
            "{}:{}",
            kind.to_ascii_uppercase(),
            value.to_ascii_lowercase()
        ))
    }
}
