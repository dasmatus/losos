//! The wallet descriptor of a public key.

use super::{base58check_decode, base58check_encode, names_a_private_key, FUNCTIONS, PREFIXES};

/// The wallet descriptor of a public key.
pub(crate) struct Descriptor;

impl Descriptor {
    /// The ranged descriptor for what the seller pasted, before the node checks
    /// it: a descriptor as given (without its checksum), or the receive chain of
    /// an extended public key. `None` for anything else, a private key included.
    pub(crate) fn descriptor_for(key: &str) -> Option<String> {
        let key = key.trim();
        if key.is_empty() || key.len() > 1024 || key.chars().any(char::is_whitespace) {
            return None;
        }
        if names_a_private_key(key) {
            return None;
        }
        if FUNCTIONS.iter().any(|f| key.starts_with(f)) {
            let body = key.split('#').next()?;
            return body.contains("/*").then(|| body.to_string());
        }
        let raw = base58check_decode(key)?;
        // version 4, depth 1, fingerprint 4, child 4, chain code 32, key 33.
        if raw.len() != 78 {
            return None;
        }
        let (_, as_read, script) = PREFIXES.iter().find(|(v, _, _)| raw[..4] == *v)?;
        let mut body = raw;
        body[..4].copy_from_slice(as_read);
        let xpub = base58check_encode(&body);
        Some(match *script {
            "sh-wpkh" => format!("sh(wpkh({xpub}/0/*))"),
            _ => format!("wpkh({xpub}/0/*)"),
        })
    }
}
