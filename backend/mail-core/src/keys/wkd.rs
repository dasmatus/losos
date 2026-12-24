//! The Web Key Directory: a key as a file on its address's own domain.

use alloc::{format, string::String};

use sha1::{Digest as _, Sha1};

use super::{Percent, PublicName};

/// Names and places in a Web Key Directory.
pub struct Wkd;

impl Wkd {
    /// z-base-32 (RFC 6189 section 5.1.6), which WKD names files in.
    fn zbase32(bytes: &[u8]) -> String {
        let letter = |at: u32| char::from(b"ybndrfg8ejkmcpqxot1uwisza345h769"[(at & 31) as usize]);
        let mut out = String::new();
        let mut buffer: u32 = 0;
        let mut bits = 0;
        for &b in bytes {
            buffer = (buffer << 8) | u32::from(b);
            bits += 8;
            while bits >= 5 {
                bits -= 5;
                out.push(letter(buffer >> bits));
            }
        }
        if bits > 0 {
            out.push(letter(buffer << (5 - bits)));
        }
        out
    }

    /// The file name WKD gives the local part of an address: SHA-1 of it in
    /// lower case, in z-base-32.
    #[must_use]
    pub fn hash(local: &str) -> String {
        Self::zbase32(&Sha1::digest(local.to_lowercase().as_bytes()))
    }

    /// The URL `domain` answers the key of `local` at, by the direct method.
    #[must_use]
    pub fn url(domain: &str, local: &str) -> String {
        format!(
            "https://{domain}/.well-known/openpgpkey/hu/{}?l={}",
            Self::hash(local),
            Percent::encode(local)
        )
    }

    /// The two places WKD says to look for `email`'s key, advanced first;
    /// `None` when its domain is not one to ask over the internet.
    #[must_use]
    pub fn urls(email: &str) -> Option<[String; 2]> {
        let (local, domain) = email.rsplit_once('@')?;
        let domain = domain.to_ascii_lowercase();
        if !PublicName::is(&domain) {
            return None;
        }
        let advanced = format!(
            "https://openpgpkey.{domain}/.well-known/openpgpkey/{domain}/hu/{}?l={}",
            Self::hash(local),
            Percent::encode(local)
        );
        Some([advanced, Self::url(&domain, local)])
    }
}
