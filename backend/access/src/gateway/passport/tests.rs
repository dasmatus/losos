use std::collections::BTreeMap;

use super::*;
use pgp::composed::{ArmorOptions, KeyType, SecretKeyParamsBuilder, SignedSecretKey};
use pgp::crypto::hash::HashAlgorithm;
use pgp::types::Password;

pub(crate) fn owner_key(user_id: &str) -> SignedSecretKey {
    SecretKeyParamsBuilder::default()
        .key_type(KeyType::Ed25519Legacy)
        .can_certify(true)
        .can_sign(true)
        .primary_user_id(user_id.into())
        .build()
        .unwrap()
        .generate(&mut rand::rng())
        .unwrap()
}

pub(crate) fn sign(key: &SignedSecretKey, text: &str) -> String {
    DetachedSignature::sign_binary_data(
        &mut rand::rng(),
        &key.primary_key,
        &Password::empty(),
        HashAlgorithm::Sha256,
        text.as_bytes(),
    )
    .unwrap()
    .to_armored_string(ArmorOptions::default())
    .unwrap()
}

pub(crate) fn armored_public(key: &SignedSecretKey) -> String {
    key.to_public_key()
        .to_armored_string(ArmorOptions::default())
        .unwrap()
}

pub(crate) fn statement(url: &str, edge_key: &str) -> Statement {
    let mut owner_payouts = BTreeMap::new();
    owner_payouts.insert(
        "base".to_string(),
        "0x52908400098527886E0F7030069857D2E4169EE7".to_string(),
    );
    Statement::build()
        .url(url.into())
        .edge_key(edge_key.into())
        .owner_payouts(owner_payouts)
        .not_after(2_000_000_000)
        .done()
}

#[test]
fn a_signed_passport_names_its_owner_and_a_forged_one_does_not() {
    let key = owner_key("Ada Gateway <ada@example.net>");
    let text = statement("http://gw.local:8080", &"ab".repeat(32)).render();
    let sig = sign(&key, &text);
    let (parsed, owner) = verify(&text, &sig, &armored_public(&key), 1_800_000_000).unwrap();
    assert_eq!(*owner.user_id(), "Ada Gateway <ada@example.net>");
    assert_eq!(owner.fingerprint().len(), 40);
    assert_eq!(*parsed.url(), "http://gw.local:8080");

    // Another URL under the same signature, another signer, an expired one.
    let other = text.replace("gw.local", "gw.evil");
    assert_eq!(
        verify(&other, &sig, &armored_public(&key), 1_800_000_000),
        Err(PassportError::Signature)
    );
    let mallory = owner_key("Mallory <m@example.net>");
    assert_eq!(
        verify(&text, &sig, &armored_public(&mallory), 1_800_000_000),
        Err(PassportError::Signature)
    );
    assert_eq!(
        verify(&text, &sig, &armored_public(&key), 2_000_000_000),
        Err(PassportError::Expired)
    );
}
