//! The digest a confidential client's secret is checked against: the
//! PBKDF2 string the box already keeps for lososd
//! (`$pbkdf2-sha512$<rounds>$<salt>$<hash>`, salt and hash in crypt's
//! adapted base64, `.` for `+`), or the secret's SHA-256 in hex, enough for
//! a long random secret.

use crate::crypto::{Stretched, Stretching};
use alloc::vec::Vec;
use anyhow::{anyhow, bail, Context};
use base64::Engine;
use core::num::NonZeroU32;
use sha2::{Digest as _, Sha256};

/// A checked digest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Digest {
    /// SHA-256 of the secret.
    Sha256(Vec<u8>),
    /// PBKDF2 with HMAC-SHA-512 or HMAC-SHA-256.
    Pbkdf2 {
        wide: bool,
        rounds: NonZeroU32,
        salt: Vec<u8>,
        hash: Vec<u8>,
    },
}

impl Digest {
    /// Read a digest from its text.
    ///
    /// # Errors
    /// When the text is neither form.
    pub fn parse(text: &str) -> anyhow::Result<Digest> {
        if let Some(rest) = text.strip_prefix('$') {
            return Self::pbkdf2(rest);
        }
        if text.len() == 64 && text.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            let bytes = (0..32)
                .map(|at| u8::from_str_radix(&text[at * 2..at * 2 + 2], 16))
                .collect::<Result<Vec<u8>, _>>()?;
            return Ok(Self::Sha256(bytes));
        }
        bail!("a secret digest is $pbkdf2-sha512$… or 64 hex characters")
    }

    fn pbkdf2(rest: &str) -> anyhow::Result<Digest> {
        let parts: Vec<&str> = rest.split('$').collect();
        let [kind, rounds, salt, hash] = parts.as_slice() else {
            bail!("a PBKDF2 digest has four parts");
        };
        let wide = match *kind {
            "pbkdf2-sha512" => true,
            "pbkdf2-sha256" => false,
            other => bail!("unknown digest kind {other:?}"),
        };
        let rounds: u32 = rounds.parse().context("the PBKDF2 rounds")?;
        let rounds = NonZeroU32::new(rounds).ok_or_else(|| anyhow!("zero PBKDF2 rounds"))?;
        let hash = Self::adapted(hash)?;
        if hash.is_empty() {
            bail!("an empty PBKDF2 hash");
        }
        Ok(Self::Pbkdf2 {
            wide,
            rounds,
            salt: Self::adapted(salt)?,
            hash,
        })
    }

    /// Decode crypt's adapted base64: the standard alphabet with `.` for
    /// `+`, no padding.
    fn adapted(text: &str) -> anyhow::Result<Vec<u8>> {
        let standard = text.replace('.', "+");
        base64::engine::general_purpose::STANDARD_NO_PAD
            .decode(standard.trim_end_matches('='))
            .map_err(anyhow::Error::msg)
            .context("a PBKDF2 field is not base64")
    }

    /// Whether `secret` matches, compared in constant time.
    #[must_use]
    pub fn matches(&self, secret: &str, stretching: &impl Stretching) -> bool {
        match self {
            Self::Sha256(want) => Self::same(&Sha256::digest(secret.as_bytes()), want),
            Self::Pbkdf2 {
                wide,
                rounds,
                salt,
                hash,
            } => stretching.matches(
                Stretched {
                    wide: *wide,
                    rounds: *rounds,
                    salt,
                    hash,
                },
                secret.as_bytes(),
            ),
        }
    }

    fn same(left: &[u8], right: &[u8]) -> bool {
        left.len() == right.len()
            && left
                .iter()
                .zip(right)
                .fold(0_u8, |acc, (one, two)| acc | (one ^ two))
                == 0
    }
}

#[cfg(test)]
mod tests {
    use super::{Digest, Stretched, Stretching};
    use crate::oauth::codes::Opaque;
    use core::num::NonZeroU32;

    /// Knows one kept hash, of the secret `hunter22`.
    struct Expecting<'h>(Stretched<'h>);

    impl Stretching for Expecting<'_> {
        fn matches(&self, kept: Stretched<'_>, secret: &[u8]) -> bool {
            kept == self.0 && secret == b"hunter22"
        }
    }

    /// Must not be asked.
    struct Unasked;

    impl Stretching for Unasked {
        fn matches(&self, _kept: Stretched<'_>, _secret: &[u8]) -> bool {
            panic!("a SHA-256 digest is not stretched")
        }
    }

    #[test]
    fn a_sha256_digest_matches_its_secret_only() {
        let hex = Opaque::digest("open sesame");
        let digest = Digest::parse(&hex).expect("hex");
        assert!(digest.matches("open sesame", &Unasked));
        assert!(!digest.matches("open sesam", &Unasked));
    }

    #[test]
    fn a_pbkdf2_digest_is_handed_on_as_kept() {
        let digest = Digest::parse("$pbkdf2-sha512$1000$./8$AAE").expect("crypt");
        let kept = Stretched {
            wide: true,
            rounds: NonZeroU32::new(1000).expect("rounds"),
            salt: &[0xfb, 0xff],
            hash: &[0, 1],
        };
        assert!(digest.matches("hunter22", &Expecting(kept)));
        assert!(!digest.matches("hunter23", &Expecting(kept)));
    }

    #[test]
    fn other_text_is_refused() {
        for text in [
            "",
            "abc",
            "$argon2id$v=19$x$y",
            "$pbkdf2-sha512$0$AA$AA",
            &"g".repeat(64),
        ] {
            assert!(Digest::parse(text).is_err(), "{text}");
        }
    }
}
