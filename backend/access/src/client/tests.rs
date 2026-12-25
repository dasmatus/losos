use super::*;
use crate::{open, HostKey, Keyring, Replay, Seal};

fn request(host: &str, now: i64) -> Request {
    Request::build()
        .v(1)
        .host(host.to_string())
        .token("losos_pat_00000000_0000000000000000000000000000000000000000".into())
        .method("GET".into())
        .path("/api/state".into())
        .ts(now)
        .nonce("0123456789abcdef0123456789abcdef".into())
        .body(serde_json::Value::Null)
        .done()
}

#[test]
fn a_call_goes_both_ways() {
    let host = HostKey::generate("LosOS box test").unwrap();
    let owner = HostKey::generate("Owner <owner@example.com>").unwrap();
    let user = UserKey::from_armored(&owner.armored_secret().unwrap()).unwrap();
    assert_eq!(user.fingerprint(), owner.fingerprint());
    assert_eq!(user.user_ids(), ["Owner <owner@example.com>"]);
    assert!(!user.needs_passphrase());
    let unlocked = user.unlock("").unwrap();
    let server = SeededKey::from_armored(host.armored_public()).unwrap();
    let now = crate::now_secs();

    let sealed = seal_call(&unlocked, &server, &request(host.fingerprint(), now)).unwrap();
    let ring = Keyring::parse(owner.armored_public()).unwrap();
    let opened = open(&host, &ring, sealed.as_bytes(), &Replay::default(), now).unwrap();
    assert_eq!(*opened.signer().fingerprint(), owner.fingerprint());

    let answer = Seal::seal(
        &host,
        opened.signer(),
        opened.request().nonce(),
        200,
        serde_json::json!({"ok": true}),
    )
    .unwrap();
    let back = open_call(&unlocked, &server, answer.as_bytes()).unwrap();
    assert_eq!(back.status(), 200);
    assert_eq!(*back.nonce(), *opened.request().nonce());
    assert_eq!(*back.body(), serde_json::json!({"ok": true}));
}

#[test]
fn an_answer_signed_by_another_key_is_refused() {
    let host = HostKey::generate("LosOS box test").unwrap();
    let impostor = HostKey::generate("Impostor").unwrap();
    let owner = HostKey::generate("Owner").unwrap();
    let user = UserKey::from_armored(&owner.armored_secret().unwrap()).unwrap();
    let unlocked = user.unlock("").unwrap();
    let server = SeededKey::from_armored(host.armored_public()).unwrap();
    let recipient = owner.as_seeded().unwrap();
    let forged = Seal::seal(&impostor, &recipient, "n", 200, serde_json::Value::Null).unwrap();
    assert_eq!(
        open_call(&unlocked, &server, forged.as_bytes()).unwrap_err(),
        AnswerError::BadSignature
    );
}

/// A gpg-shaped key: Ed25519 primary, Curve25519 subkey, both under
/// `passphrase`.
fn protected(passphrase: &str) -> String {
    use pgp::composed::{EncryptionCaps, KeyType, SecretKeyParamsBuilder, SubkeyParamsBuilder};
    use pgp::crypto::ecc_curve::ECCCurve;
    let subkey = SubkeyParamsBuilder::default()
        .key_type(KeyType::ECDH(ECCCurve::Curve25519Legacy))
        .can_encrypt(EncryptionCaps::All)
        .passphrase(Some(passphrase.into()))
        .build()
        .unwrap();
    let params = SecretKeyParamsBuilder::default()
        .key_type(KeyType::Ed25519Legacy)
        .can_certify(true)
        .can_sign(true)
        .primary_user_id("Locked <locked@example.com>".into())
        .passphrase(Some(passphrase.into()))
        .subkeys(vec![subkey])
        .build()
        .unwrap();
    let key = params.generate(&mut rand::rng()).unwrap();
    key.to_armored_string(ArmorOptions::default()).unwrap()
}

#[test]
fn a_key_under_a_passphrase_opens_only_with_it() {
    let host = HostKey::generate("LosOS box test").unwrap();
    let user = UserKey::from_armored(&protected("correct horse")).unwrap();
    assert!(user.needs_passphrase());
    assert_eq!(
        user.unlock("wrong").err(),
        Some(UserKeyError::WrongPassphrase)
    );
    let unlocked = user.unlock("correct horse").unwrap();
    let server = SeededKey::from_armored(host.armored_public()).unwrap();
    let now = crate::now_secs();
    let sealed = seal_call(&unlocked, &server, &request(host.fingerprint(), now)).unwrap();
    let ring = Keyring::parse(&user.armored_public().unwrap()).unwrap();
    let opened = open(&host, &ring, sealed.as_bytes(), &Replay::default(), now).unwrap();
    let answer = Seal::seal(&host, opened.signer(), "n", 204, serde_json::Value::Null).unwrap();
    assert_eq!(
        open_call(&unlocked, &server, answer.as_bytes())
            .unwrap()
            .status(),
        204
    );
}

#[test]
fn a_public_key_or_noise_is_not_a_user_key() {
    let owner = HostKey::generate("Owner").unwrap();
    assert_eq!(
        UserKey::from_armored(owner.armored_public()).unwrap_err(),
        UserKeyError::NotSecret
    );
    assert_eq!(
        UserKey::from_armored("hello").unwrap_err(),
        UserKeyError::NotArmoured
    );
}
