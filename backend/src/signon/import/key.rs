//! Authelia's storage encryption, to open what it sealed: AES-256-GCM, the
//! nonce first. The key and the associated data depend on the database's
//! schema: before 25 the key is the SHA-256 of the configured key and there
//! is no associated data; from 25 the key comes from HKDF-SHA256, and the
//! data names the table and column, and from 26 the row too.

use ring::aead::{Aad, LessSafeKey, Nonce, UnboundKey, AES_256_GCM, NONCE_LEN};

/// How values are bound, by schema version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scheme {
    /// Schema 24 and older.
    Plain,
    /// Schema 25 (never released, read all the same).
    Column,
    /// Schema 26 and newer.
    Row,
}

impl Scheme {
    /// The scheme of a database at schema `version`.
    #[must_use]
    pub fn of(version: i64) -> Scheme {
        match version {
            ..25 => Self::Plain,
            25 => Self::Column,
            _ => Self::Row,
        }
    }

    /// The associated data for a value in `table`'s `column` of `row`,
    /// with `issuer` for the values Authelia binds to one.
    #[must_use]
    pub fn aad(self, table: &str, column: &str, row: &str, issuer: Option<&str>) -> Vec<u8> {
        let text = match (self, issuer) {
            (Self::Plain, _) => String::new(),
            (Self::Column, None) => format!("authelia:storage:{table}:{column}"),
            (Self::Column, Some(by)) => format!("authelia:storage:{table}:{by}:{column}"),
            (Self::Row, None) => format!("authelia:storage:{table}:{column}:{row}"),
            (Self::Row, Some(by)) => format!("authelia:storage:{table}:{column}:{row}:{by}"),
        };
        text.into_bytes()
    }

    /// The HKDF info Authelia derives its key with.
    fn info(self) -> &'static [u8] {
        match self {
            Self::Plain => b"",
            Self::Column | Self::Row => b"authelia:kdf:storage:encryption_key:v1",
        }
    }
}

/// Authelia's key, ready to open values.
pub struct AutheliaKey {
    key: LessSafeKey,
    scheme: Scheme,
}

impl std::fmt::Debug for AutheliaKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("AutheliaKey(<redacted>)")
    }
}

impl AutheliaKey {
    /// The key from the configured key's file `material`, read as Authelia
    /// reads it (newlines at the end dropped), for a database in `scheme`.
    ///
    /// # Errors
    /// When the material is empty.
    pub fn new(material: &[u8], scheme: Scheme) -> anyhow::Result<AutheliaKey> {
        let end = material
            .iter()
            .rposition(|byte| *byte != b'\n')
            .map_or(0, |at| at + 1);
        let raw = &material[..end];
        if raw.is_empty() {
            anyhow::bail!("Authelia's storage key is empty");
        }
        let mut bytes = [0_u8; 32];
        match scheme {
            Scheme::Plain => {
                bytes.copy_from_slice(ring::digest::digest(&ring::digest::SHA256, raw).as_ref());
            }
            Scheme::Column | Scheme::Row => {
                let salt = ring::hkdf::Salt::new(ring::hkdf::HKDF_SHA256, &[]);
                let info = [scheme.info()];
                salt.extract(raw)
                    .expand(&info, ring::hkdf::HKDF_SHA256)
                    .and_then(|okm| okm.fill(&mut bytes))
                    .map_err(|_| anyhow::anyhow!("Authelia's key could not be derived"))?;
            }
        }
        let unbound = UnboundKey::new(&AES_256_GCM, &bytes)
            .map_err(|_| anyhow::anyhow!("Authelia's key could not be made"))?;
        Ok(AutheliaKey {
            key: LessSafeKey::new(unbound),
            scheme,
        })
    }

    /// The scheme this key opens values of.
    #[must_use]
    pub fn scheme(&self) -> Scheme {
        self.scheme
    }

    /// The plain value of `sealed`, bound to `aad`, if this key sealed it.
    #[must_use]
    pub fn open(&self, sealed: &[u8], aad: &[u8]) -> Option<Vec<u8>> {
        if sealed.len() <= NONCE_LEN {
            return None;
        }
        let (nonce, body) = sealed.split_at(NONCE_LEN);
        let nonce = Nonce::try_assume_unique_for_key(nonce).ok()?;
        let mut body = body.to_vec();
        let plain = self
            .key
            .open_in_place(nonce, Aad::from(aad), &mut body)
            .ok()?;
        Some(plain.to_vec())
    }
}
