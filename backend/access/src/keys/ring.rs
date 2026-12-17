//! The owner's seeded keys, read from `losos.access.gpgKeys`.

use std::path::Path;

use pgp::composed::{Deserializable, SignedPublicKey};

use super::{pgp_err, KeyError, SeededKey, BEGIN};

/// The owner's seeded keys, in the order they were listed.
#[derive(Clone, Debug, Default)]
pub struct Keyring {
    keys: Vec<SeededKey>,
}

impl Keyring {
    /// Every public key block in `text` (`losos.access.gpgKeys`, joined). A
    /// block that does not parse, or a key that could never be answered,
    /// fails the whole ring: a typo in the seed should be loud at start.
    /// # Errors
    /// Why the key cannot be used.
    pub fn parse(text: &str) -> Result<Keyring, KeyError> {
        let mut keys: Vec<SeededKey> = Vec::new();
        for block in text.split(BEGIN).skip(1) {
            let armored = format!("{BEGIN}{block}");
            let (key, _) =
                SignedPublicKey::from_string(&armored).map_err(pgp_err("a seeded GPG key"))?;
            let seeded = SeededKey::from_key(key)?;
            if !keys.iter().any(|k| k.fingerprint == seeded.fingerprint) {
                keys.push(seeded);
            }
        }
        Ok(Keyring { keys })
    }

    /// The ring at `path`; no file is an empty ring (no keys were seeded).
    ///
    /// # Errors
    /// Why the key cannot be used.
    pub fn load(path: &Path) -> Result<Keyring, KeyError> {
        match std::fs::read_to_string(path) {
            Ok(text) => Keyring::parse(&text),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Keyring::default()),
            Err(source) => Err(KeyError::Io {
                what: format!("reading {}", path.display()),
                source,
            }),
        }
    }

    #[must_use]
    pub fn keys(&self) -> &[SeededKey] {
        &self.keys
    }

    #[must_use]
    pub fn get(&self, fingerprint: &str) -> Option<&SeededKey> {
        self.keys
            .iter()
            .find(|k| k.fingerprint.eq_ignore_ascii_case(fingerprint))
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.keys.is_empty()
    }
}
