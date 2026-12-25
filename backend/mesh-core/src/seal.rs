//! The signature file beside the mesh's `modules/overrides.nix`. Every box
//! signs the text it pushes with its own Ed25519 key, and a box takes one
//! only when the file verifies against a key it trusts. The statement names
//! the box and the moment, so that time decides a clash and not the
//! commit's own, which anyone with write access sets.

use alloc::format;
use alloc::string::{String, ToString as _};
use alloc::vec::Vec;

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use ed25519_dalek::{Signature, VerifyingKey};
use losos_state_core::autoprovision::BoxName;

use crate::digest::Hex;
use crate::fault::Fault;
use crate::signed::Signed;

/// The words of the signature file, one per line, in this order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Line {
    Header,
    Box,
    At,
    Key,
    Sig,
}

impl Line {
    pub(crate) fn word(self) -> &'static str {
        match self {
            Line::Header => "losos mesh signature v1",
            Line::Box => "box",
            Line::At => "at",
            Line::Key => "key",
            Line::Sig => "sig",
        }
    }
}

/// What a signature covers: the box, the moment, and the SHA-256 of the
/// text without the whitespace around it (`git show` callers trim it).
pub(crate) struct Statement;

impl Statement {
    pub(crate) fn bytes(text: &str, box_name: &str, at: i64) -> Vec<u8> {
        let sha = Hex::sha256(text.trim().as_bytes());
        format!("losos mesh configuration v1\nbox {box_name}\nat {at}\nsha256 {sha}\n").into_bytes()
    }
}

/// The signature file next to the mesh's overrides, read and checked.
pub struct Seal;

impl Seal {
    /// Where the signature rides in the mirror's tree.
    #[must_use]
    pub fn path() -> &'static str {
        "modules/overrides.nix.sig"
    }

    /// Check `seal` (the file's text, `None` when absent) against `text` and
    /// the keys this box trusts.
    ///
    /// # Errors
    /// With the [`Fault`] that stops it.
    pub fn verify(seal: Option<&str>, text: &str, trusted: &[String]) -> Result<Signed, Fault> {
        let seal = seal.ok_or(Fault::Unsigned)?;
        let mut lines = seal.lines();
        if lines.next() != Some(Line::Header.word()) {
            return Err(Fault::Malformed(Line::Header.word()));
        }
        let mut field = |line: Line| {
            lines
                .next()
                .and_then(|text| text.strip_prefix(line.word()))
                .and_then(|text| text.strip_prefix(' '))
                .ok_or(Fault::Malformed(line.word()))
        };
        let box_name = field(Line::Box)?;
        BoxName::check(box_name).map_err(|_| Fault::Malformed(Line::Box.word()))?;
        let at = field(Line::At)?
            .parse::<i64>()
            .map_err(|_| Fault::Malformed(Line::At.word()))?;
        let key = field(Line::Key)?;
        let signature = field(Line::Sig)?;
        if !trusted.iter().any(|known| known.trim() == key) {
            return Err(Fault::Untrusted {
                box_name: box_name.to_string(),
                key: key.to_string(),
            });
        }
        let raw_key = key
            .strip_prefix("ed25519:")
            .and_then(|encoded| STANDARD.decode(encoded).ok())
            .ok_or(Fault::Malformed(Line::Key.word()))?;
        let raw_signature = STANDARD
            .decode(signature)
            .map_err(|_| Fault::Malformed(Line::Sig.word()))?;
        if !Ed25519::holds(
            &raw_key,
            &Statement::bytes(text, box_name, at),
            &raw_signature,
        ) {
            return Err(Fault::Forged);
        }
        Ok(Signed::build()
            .box_name(box_name.to_string())
            .key(key.to_string())
            .at(at)
            .done())
    }
}

/// Ed25519 as the box checks it: raw key and signature bytes.
pub(crate) struct Ed25519;

impl Ed25519 {
    /// Whether `signature` is `key`'s over `message`. Bytes that are no key
    /// or no signature hold nothing.
    pub(crate) fn holds(key: &[u8], message: &[u8], signature: &[u8]) -> bool {
        let Ok(key) = VerifyingKey::try_from(key) else {
            return false;
        };
        Signature::from_slice(signature)
            .is_ok_and(|signed| key.verify_strict(message, &signed).is_ok())
    }
}
