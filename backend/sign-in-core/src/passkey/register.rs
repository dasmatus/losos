//! Checking a new passkey: the browser's account of the ceremony, then
//! the authenticator data inside the attestation object. The attestation
//! statement is not checked: the box asks for none, and takes any key.

use super::auth_data::{AuthData, Flag};
use super::cbor::{Cbor, Field};
use super::client_data::{Ceremony, ClientData};
use super::cose::CoseKey;
use super::party::Party;
use super::wire::{Attestation, Base64Url, Credential};
use alloc::vec::Vec;

/// A passkey that passed, to be kept.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, take(id, cose))]
pub struct NewKey {
    challenge: Vec<u8>,
    id: Vec<u8>,
    cose: Vec<u8>,
    sign_count: u32,
}

/// The check.
pub struct Registration;

impl Registration {
    /// The key in `reply`, if it was made for `party` with the person
    /// present; its challenge is the caller's to match.
    #[must_use]
    pub fn check(party: &Party, reply: &Credential<Attestation>) -> Option<NewKey> {
        let id = reply.key_id()?;
        let client = Base64Url::decode(reply.response().client_data_json())?;
        let challenge = ClientData::challenge(&client, Ceremony::Create, party)?;
        let object = Cbor::whole(&Base64Url::decode(reply.response().attestation_object())?)?;
        let data = AuthData::parse(Cbor::bytes(&object, Field::Text("authData"))?)?;
        if !data.for_party(party.id()) || !data.has(Flag::UserPresent) {
            return None;
        }
        let sign_count = data.sign_count();
        let attested = data.into_attested()?;
        CoseKey::parse(attested.cose())?;
        (*attested.id() == id).then_some(NewKey {
            challenge,
            id,
            cose: attested.into_cose(),
            sign_count,
        })
    }
}
