//! The signed envelope on the wire, checked against the issuer's key and
//! against what the receiving box already holds.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use serde::Deserialize;

use super::{Claims, Refusal, Word};
use crate::seal::Ed25519;

/// The signed envelope on the wire. Its signature is over the compact JSON of
/// `claims` alone.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Assertion {
    claims: Claims,
    signature: String,
}

/// The group and sequence a receiving box already holds for a person.
#[derive(Debug, Clone, Default, PartialEq, Eq, losos_fields::Fields)]
#[fields(build)]
pub struct Existing {
    groups: Vec<String>,
    sequence: u64,
    disabled: bool,
}

impl Existing {
    fn is_admin(&self) -> bool {
        !self.disabled
            && self
                .groups
                .iter()
                .any(|group| group == Word::Admins.as_str())
    }
}

/// An assertion whose signature and claims have both been checked.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get)]
pub struct Checked {
    name: String,
    claims: Claims,
}

/// The issuer keys an admin has opted into, by issuer.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct IssuerKeys(BTreeMap<String, Vec<u8>>);

impl IssuerKeys {
    /// The keys from `{"issuer": "base64 key"}`.
    ///
    /// # Errors
    /// [`Refusal::Format`] when a key is not 32 bytes of base64.
    pub fn from_json(raw: &str) -> Result<Self, Refusal> {
        let doc: BTreeMap<String, String> =
            serde_json::from_str(raw).map_err(|_| Refusal::Format)?;
        doc.into_iter()
            .map(|(issuer, key)| {
                let bytes = STANDARD.decode(key).map_err(|_| Refusal::Format)?;
                if bytes.len() != 32 {
                    return Err(Refusal::Format);
                }
                Ok((issuer, bytes))
            })
            .collect::<Result<_, _>>()
            .map(Self)
    }

    #[must_use]
    pub fn get(&self, issuer: &str) -> Option<&[u8]> {
        self.0.get(issuer).map(Vec::as_slice)
    }
}

impl Assertion {
    fn read(wire: &str) -> Result<Self, Refusal> {
        serde_json::from_str(wire).map_err(|_| Refusal::Format)
    }

    /// The issuer named by an unsigned envelope, before a key is looked up.
    ///
    /// # Errors
    /// [`Refusal::Format`] when it is not an envelope.
    pub fn issuer(wire: &str) -> Result<String, Refusal> {
        Self::read(wire).map(|envelope| envelope.claims.issuer().clone())
    }

    /// Verify one signed assertion against the issuer's Ed25519 public key.
    ///
    /// # Errors
    /// With the [`Refusal`] that names what fails.
    pub fn verify(wire: &str, public_key: &[u8], now: u64) -> Result<Checked, Refusal> {
        let envelope = Self::read(wire)?;
        let payload = serde_json::to_vec(&envelope.claims).map_err(|_| Refusal::Format)?;
        let signature = STANDARD
            .decode(&envelope.signature)
            .map_err(|_| Refusal::Format)?;
        if !Ed25519::holds(public_key, &payload, &signature) {
            return Err(Refusal::Signature);
        }
        let name = envelope.claims.local_name(now)?;
        Ok(Checked {
            name,
            claims: envelope.claims,
        })
    }

    /// Verify against what this box holds: a lower sequence brings back no
    /// removed group, and nobody replaces the last local administrator.
    ///
    /// # Errors
    /// With the [`Refusal`] that names what fails.
    pub fn verify_with_existing(
        wire: &str,
        public_key: &[u8],
        now: u64,
        existing: &BTreeMap<String, Existing>,
    ) -> Result<Checked, Refusal> {
        let checked = Self::verify(wire, public_key, now)?;
        let held = existing.get(&checked.name);
        if held.is_some_and(|person| person.sequence > checked.claims.sequence()) {
            return Err(Refusal::Stale);
        }
        let another_admin = existing
            .iter()
            .any(|(other, person)| other != &checked.name && person.is_admin());
        let was_admin = held.is_some_and(Existing::is_admin);
        if was_admin && !checked.claims.makes_admin() && !another_admin {
            return Err(Refusal::LastAdmin);
        }
        Ok(checked)
    }
}
