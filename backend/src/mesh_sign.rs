//! `mesh_sign` — signatures on the mesh configuration mirror.
//!
//! Every box that pushes the mesh's `modules/overrides.nix` signs it with its
//! own Ed25519 key (the `mesh-config-key` credential), and the signature
//! rides the same commit as `modules/overrides.nix.sig`. A box takes the
//! mirror's text only when that file verifies against a key it trusts
//! (`losos.autoprovision.trustedKeys`, plus its own), and the netboot
//! provision refuses an unsigned mirror the same way. The signed statement
//! names the box and the moment it pushed, so a clash is decided by that
//! time rather than the commit's own, which anyone with write access sets.

use base64::Engine as _;
use ring::signature::{Ed25519KeyPair, KeyPair, UnparsedPublicKey, ED25519};

mod fault;
mod held;
#[cfg(test)]
mod tests;

pub use fault::Fault;
pub use held::Held;

/// The words of the signature file, one per line, in this order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Line {
    Header,
    Box,
    At,
    Key,
    Sig,
}

impl Line {
    fn word(self) -> &'static str {
        match self {
            Line::Header => "losos mesh signature v1",
            Line::Box => "box",
            Line::At => "at",
            Line::Key => "key",
            Line::Sig => "sig",
        }
    }
}

/// A signature that checked out: who signed, with which key, and when.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Signed {
    pub box_name: String,
    pub key: String,
    pub at: i64,
}

impl Signed {
    /// Refuse a signature dated more than five minutes past this box's clock
    /// (it would win every clash), or older than the last one this box took
    /// or pushed: an old signed text replayed onto the mirror is a rollback.
    pub(crate) fn check_time(&self, now: i64, last: Option<i64>) -> Result<(), String> {
        if self.at > now + 300 {
            return Err(format!(
                "it is signed for {}, ahead of this box's clock ({now})",
                self.at
            ));
        }
        match last {
            Some(last) if self.at < last => Err(format!(
                "it is signed at {}, older than the configuration this box already has ({last})",
                self.at
            )),
            _ => Ok(()),
        }
    }
}

/// One box's signing key (the `mesh-config-key` credential, 32 hex bytes).
pub struct MeshKey(Ed25519KeyPair);

impl std::fmt::Debug for MeshKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("MeshKey").field(&self.public()).finish()
    }
}

impl MeshKey {
    /// The key from the credential's text: 64 hex digits, the Ed25519 seed.
    pub(crate) fn from_hex(text: &str) -> anyhow::Result<Self> {
        let text = text.trim();
        let seed: Vec<u8> = (0..text.len())
            .step_by(2)
            .map(|i| {
                text.get(i..i + 2)
                    .and_then(|b| u8::from_str_radix(b, 16).ok())
            })
            .collect::<Option<_>>()
            .filter(|s: &Vec<u8>| s.len() == 32)
            .ok_or_else(|| anyhow::anyhow!("the mesh signing key is not 32 bytes of hex"))?;
        Ed25519KeyPair::from_seed_unchecked(&seed)
            .map(Self)
            .map_err(|_| anyhow::anyhow!("the mesh signing key was refused"))
    }

    /// `ed25519:<base64>`, the form `losos.autoprovision.trustedKeys` lists.
    pub(crate) fn public(&self) -> String {
        let raw = self.0.public_key().as_ref();
        format!(
            "ed25519:{}",
            base64::engine::general_purpose::STANDARD.encode(raw)
        )
    }

    /// The signature file for `text`, pushed by `box_name` at `at`.
    pub(crate) fn seal(&self, text: &str, box_name: &str, at: i64) -> String {
        let sig = self.0.sign(&Statement::bytes(text, box_name, at));
        let sig = base64::engine::general_purpose::STANDARD.encode(sig.as_ref());
        format!(
            "{}\n{} {box_name}\n{} {at}\n{} {}\n{} {sig}\n",
            Line::Header.word(),
            Line::Box.word(),
            Line::At.word(),
            Line::Key.word(),
            self.public(),
            Line::Sig.word(),
        )
    }
}

/// What a signature covers: the box, the moment, and the SHA-256 of the
/// text without the whitespace around it (`git show` callers trim it).
struct Statement;

impl Statement {
    fn bytes(text: &str, box_name: &str, at: i64) -> Vec<u8> {
        let digest = ring::digest::digest(&ring::digest::SHA256, text.trim().as_bytes());
        let hex: String = crate::io_backend::hex(digest.as_ref());
        format!("losos mesh configuration v1\nbox {box_name}\nat {at}\nsha256 {hex}\n").into_bytes()
    }
}

/// The signature file next to the mesh's overrides, read and checked.
pub struct Seal;

impl Seal {
    /// Where the signature rides in the mirror's tree.
    pub(crate) fn path() -> &'static str {
        "modules/overrides.nix.sig"
    }

    /// Check `seal` (the file's text, `None` when absent) against `text` and
    /// the keys this box trusts.
    pub(crate) fn verify(
        seal: Option<&str>,
        text: &str,
        trusted: &[String],
    ) -> Result<Signed, Fault> {
        let seal = seal.ok_or(Fault::Unsigned)?;
        let mut lines = seal.lines();
        if lines.next() != Some(Line::Header.word()) {
            return Err(Fault::Malformed(Line::Header.word()));
        }
        let mut field = |line: Line| {
            lines
                .next()
                .and_then(|l| l.strip_prefix(line.word()))
                .and_then(|l| l.strip_prefix(' '))
                .ok_or(Fault::Malformed(line.word()))
        };
        let box_name = field(Line::Box)?;
        crate::autoprovision::check_box_name(box_name)
            .map_err(|_| Fault::Malformed(Line::Box.word()))?;
        let at = field(Line::At)?
            .parse::<i64>()
            .map_err(|_| Fault::Malformed(Line::At.word()))?;
        let key = field(Line::Key)?;
        let sig = field(Line::Sig)?;
        if !trusted.iter().any(|k| k.trim() == key) {
            return Err(Fault::Untrusted {
                box_name: box_name.to_string(),
                key: key.to_string(),
            });
        }
        let b64 = base64::engine::general_purpose::STANDARD;
        let raw_key = key
            .strip_prefix("ed25519:")
            .and_then(|k| b64.decode(k).ok())
            .ok_or(Fault::Malformed(Line::Key.word()))?;
        let raw_sig = b64
            .decode(sig)
            .map_err(|_| Fault::Malformed(Line::Sig.word()))?;
        UnparsedPublicKey::new(&ED25519, raw_key)
            .verify(&Statement::bytes(text, box_name, at), &raw_sig)
            .map_err(|_| Fault::Forged)?;
        Ok(Signed {
            box_name: box_name.to_string(),
            key: key.to_string(),
            at,
        })
    }
}
