//! The options a page hands to `navigator.credentials`: binary values as
//! base64url, which the page's script turns back into bytes.

use super::cose::Alg;
use super::party::Party;
use super::wire::Base64Url;
use alloc::vec::Vec;
use serde_json::{json, Value};

/// How long the browser waits for the person, in milliseconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Timeout {
    Ceremony,
}

impl Timeout {
    #[must_use]
    pub fn millis(self) -> u64 {
        match self {
            Self::Ceremony => 300_000,
        }
    }
}

/// Who a new passkey is for.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(build)]
pub struct Holder<'a> {
    handle: &'a [u8],
    name: &'a str,
    display_name: &'a str,
}

/// The two option documents.
pub struct Options;

impl Options {
    fn descriptors(ids: &[Vec<u8>]) -> Vec<Value> {
        ids.iter()
            .map(|id| json!({ "type": "public-key", "id": Base64Url::encode(id) }))
            .collect()
    }

    /// Options to make a passkey for `holder`, not again on a key that
    /// holds one of `existing` already. It asks for the PRF extension:
    /// Chat unlocks its keys with the same passkey, and some
    /// authenticators give PRF only to a passkey made with it.
    #[must_use]
    pub fn create(
        party: &Party,
        holder: &Holder<'_>,
        challenge: &[u8],
        existing: &[Vec<u8>],
    ) -> Value {
        let params: Vec<Value> = Alg::all()
            .iter()
            .map(|alg| json!({ "type": "public-key", "alg": alg.number() }))
            .collect();
        json!({ "publicKey": {
            "rp": { "id": party.id(), "name": Party::display_name() },
            "user": {
                "id": Base64Url::encode(holder.handle),
                "name": holder.name,
                "displayName": holder.display_name,
            },
            "challenge": Base64Url::encode(challenge),
            "pubKeyCredParams": params,
            "timeout": Timeout::Ceremony.millis(),
            "attestation": "none",
            "authenticatorSelection": {
                "residentKey": "preferred",
                "requireResidentKey": false,
                "userVerification": "preferred",
            },
            "excludeCredentials": Self::descriptors(existing),
            "extensions": { "prf": {} },
        }})
    }

    /// Options to sign with one of `allowed`, or with any passkey kept on
    /// the device for this box when `allowed` is empty (then the key must
    /// check the person, since no password came first).
    #[must_use]
    pub fn get(party: &Party, challenge: &[u8], allowed: &[Vec<u8>]) -> Value {
        let verification = if allowed.is_empty() {
            "required"
        } else {
            "preferred"
        };
        json!({ "publicKey": {
            "challenge": Base64Url::encode(challenge),
            "rpId": party.id(),
            "timeout": Timeout::Ceremony.millis(),
            "userVerification": verification,
            "allowCredentials": Self::descriptors(allowed),
        }})
    }
}
