//! Checking a signature from a kept passkey: the browser's account of the
//! ceremony, the authenticator data, the signature over both, and the
//! counter, which a copied key gives away by going backwards.

use super::auth_data::{AuthData, Flag};
use super::client_data::{Ceremony, ClientData};
use super::cose::CoseKey;
use super::party::Party;
use super::wire::{AssertionReply, Base64Url, Credential};
use crate::crypto::Signatures;
use alloc::vec::Vec;
use sha2::{Digest, Sha256};

/// A decoded answer, before it is checked against a kept key.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(challenge, id, user_handle))]
pub struct Asserted {
    challenge: Vec<u8>,
    id: Vec<u8>,
    user_handle: Option<Vec<u8>>,
    client_data: Vec<u8>,
    auth_data: Vec<u8>,
    signature: Vec<u8>,
}

impl Asserted {
    /// Read `reply`, if it is a sign-in ceremony from a page of `party`.
    #[must_use]
    pub fn read(party: &Party, reply: &Credential<AssertionReply>) -> Option<Asserted> {
        let answer = reply.response();
        let client_data = Base64Url::decode(answer.client_data_json())?;
        let challenge = ClientData::challenge(&client_data, Ceremony::Get, party)?;
        let user_handle = match answer.user_handle().as_deref() {
            None | Some("") => None,
            Some(text) => Some(Base64Url::decode(text)?),
        };
        Some(Asserted {
            challenge,
            id: reply.key_id()?,
            user_handle,
            client_data,
            auth_data: Base64Url::decode(answer.authenticator_data())?,
            signature: Base64Url::decode(answer.signature())?,
        })
    }

    /// The key's new counter, if the key in `cose` with counter `count`
    /// signed this for `party`; `checked` asks that the key checked the
    /// person (a PIN, a fingerprint) as well.
    #[must_use]
    pub fn verify(
        &self,
        signatures: &impl Signatures,
        party: &Party,
        cose: &[u8],
        count: u32,
        checked: bool,
    ) -> Option<u32> {
        let data = AuthData::parse(&self.auth_data)?;
        let flags_ok = data.has(Flag::UserPresent) && (!checked || data.has(Flag::UserVerified));
        if !data.for_party(party.id()) || !flags_ok {
            return None;
        }
        let key = CoseKey::parse(cose)?;
        let mut message = self.auth_data.clone();
        message.extend_from_slice(&Sha256::digest(&self.client_data));
        if !key.verifies(signatures, &message, &self.signature) {
            return None;
        }
        let counted = count != 0 || data.sign_count() != 0;
        (!counted || data.sign_count() > count).then_some(data.sign_count())
    }
}
