//! Signed identity facts from a person's home box.
//!
//! A vouched assertion says who someone is, which groups they hold there and
//! when the statement expires. It carries no password, hash or token: the
//! receiving box writes a local account only after it checks the issuer's key,
//! the subject's server, the expiry and the sequence against what it already
//! knows. [`VOUCHED_HEADER`] is the one header a proxy may forward.

use std::collections::BTreeMap;

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use ring::signature::{UnparsedPublicKey, ED25519};
use serde::{Deserialize, Serialize};

/// The only header used to carry an assertion to a proxied backend.
pub const VOUCHED_HEADER: &str = "x-losos-vouched-assertion";

/// JSON object of issuer name to base64 Ed25519 public key, set by the admin
/// who opts into vouching for people from that issuer.
pub const KEYS_ENV: &str = "LOSOS_VOUCHED_KEYS";

const ADMINS: &str = "losos-admins";
const OWNER: &str = "losos-owner";
const RESERVED: [&str; 1] = ["notshared"];
const SECRET_WORDS: [&str; 4] = ["password", "hash", "token", "secret"];

/// What an issuer says about one person. Unknown fields are refused, so a
/// signer cannot slip a password past the wire format.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Claims {
    pub issuer: String,
    pub subject: String,
    pub display_name: String,
    pub email: String,
    pub groups: Vec<String>,
    pub sequence: u64,
    pub expires_at: u64,
    pub preferences: BTreeMap<String, String>,
}

/// The signed envelope on the wire. Its signature is over the compact JSON of
/// `claims` alone.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Envelope {
    claims: Claims,
    signature: String,
}

/// The group and sequence a receiving box already holds for a person.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Existing {
    pub groups: Vec<String>,
    pub sequence: u64,
    pub disabled: bool,
}

/// Why an assertion was not accepted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    Format,
    Signature,
    Expired,
    Issuer,
    Stale,
    Owner,
    Reserved,
    Group,
    LastAdmin,
}

impl Refusal {
    /// The words returned to an admin who posted an unusable assertion.
    pub fn detail(self) -> &'static str {
        match self {
            Self::Format => "the assertion is not in the vouched format",
            Self::Signature => "the issuer's key does not sign this assertion",
            Self::Expired => "the assertion has expired",
            Self::Issuer => "the subject is not on the issuing server",
            Self::Stale => "a newer assertion has already been applied",
            Self::Owner => "the owner's account is not federated",
            Self::Reserved => "that name belongs to one of the box's own accounts",
            Self::Group => "an issuer cannot grant the administrators group",
            Self::LastAdmin => "the last administrator cannot be removed by an assertion",
        }
    }
}

/// An assertion whose signature and claims have both been checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Checked {
    pub name: String,
    pub claims: Claims,
}

/// The issuer keys an admin has opted into, as `{"issuer": "base64 key"}`.
pub fn keys_from_json(raw: &str) -> Result<BTreeMap<String, Vec<u8>>, Refusal> {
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
        .collect()
}

/// Check the identity facts without a signature or a people file. Returns the
/// local name this person takes on the receiving box.
pub fn validate(claims: &Claims, now: u64) -> Result<String, Refusal> {
    if now > claims.expires_at {
        return Err(Refusal::Expired);
    }
    if claims.preferences.keys().any(|key| {
        let lower = key.to_ascii_lowercase();
        SECRET_WORDS.iter().any(|word| lower.contains(word))
    }) {
        return Err(Refusal::Format);
    }
    if claims.groups.iter().any(|g| g == ADMINS) {
        return Err(Refusal::Group);
    }

    let local = claims
        .subject
        .strip_prefix('@')
        .and_then(|rest| rest.split_once(':'))
        .map(|(local, server)| {
            if !local.is_empty() && server == claims.issuer {
                Some(local)
            } else {
                None
            }
        })
        .flatten()
        .ok_or(Refusal::Issuer)?;

    if local == OWNER {
        return Err(Refusal::Owner);
    }
    if RESERVED.contains(&local) {
        return Err(Refusal::Reserved);
    }
    if local.is_empty()
        || local.chars().count() > 32
        || !local
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '.' | '-' | '_'))
    {
        return Err(Refusal::Format);
    }
    Ok(local.to_string())
}

/// The issuer named by an unsigned envelope, before a key is looked up.
pub fn issuer(wire: &str) -> Result<String, Refusal> {
    let envelope: Envelope = serde_json::from_str(wire).map_err(|_| Refusal::Format)?;
    Ok(envelope.claims.issuer)
}

/// Verify one signed assertion against the issuer's Ed25519 public key.
pub fn verify(wire: &str, public_key: &[u8], now: u64) -> Result<Checked, Refusal> {
    let envelope: Envelope = serde_json::from_str(wire).map_err(|_| Refusal::Format)?;
    let payload = serde_json::to_vec(&envelope.claims).map_err(|_| Refusal::Format)?;
    let signature = STANDARD
        .decode(&envelope.signature)
        .map_err(|_| Refusal::Format)?;
    UnparsedPublicKey::new(&ED25519, public_key)
        .verify(&payload, &signature)
        .map_err(|_| Refusal::Signature)?;
    let name = validate(&envelope.claims, now)?;
    Ok(Checked {
        name,
        claims: envelope.claims,
    })
}

/// Verify an assertion against what the receiving box already holds. A lower
/// sequence cannot bring back groups an admin removed, and the last local
/// administrator cannot be replaced by someone from another box.
pub fn verify_with_existing(
    wire: &str,
    public_key: &[u8],
    now: u64,
    existing: &BTreeMap<String, Existing>,
) -> Result<Checked, Refusal> {
    let checked = verify(wire, public_key, now)?;
    let held = existing.get(&checked.name);
    if held.is_some_and(|p| p.sequence > checked.claims.sequence) {
        return Err(Refusal::Stale);
    }
    let was_admin = held.is_some_and(|p| !p.disabled && p.groups.iter().any(|g| g == ADMINS));
    let is_admin = checked.claims.groups.iter().any(|g| g == ADMINS);
    let another_admin = existing.iter().any(|(other, p)| {
        other != &checked.name && !p.disabled && p.groups.iter().any(|g| g == ADMINS)
    });
    if was_admin && !is_admin && !another_admin {
        return Err(Refusal::LastAdmin);
    }
    Ok(checked)
}
