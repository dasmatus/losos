//! The post-quantum subkey's tests: who a call is sealed to, and the
//! upgrade of a host key made before the subkey existed.

use pgp::composed::{Esk, Message, SecretKeyParamsBuilder};
use pgp::crypto::ecc_curve::ECCCurve;

use super::*;
use crate::{open, seal_call, Keyring, Replay, Request, UserKey};

/// A host key as boxes made them before this file: Curve25519 only.
fn classical(user_id: &str) -> SignedSecretKey {
    let subkey = SubkeyParamsBuilder::default()
        .key_type(KeyType::ECDH(ECCCurve::Curve25519Legacy))
        .can_encrypt(EncryptionCaps::All)
        .build()
        .unwrap();
    SecretKeyParamsBuilder::default()
        .key_type(KeyType::Ed25519Legacy)
        .can_certify(true)
        .can_sign(true)
        .primary_user_id(user_id.into())
        .subkeys(vec![subkey])
        .build()
        .unwrap()
        .generate(&mut rand::rng())
        .unwrap()
}

/// The algorithm of every session key `armored` carries.
fn session_keys(armored: &str) -> Vec<PublicKeyAlgorithm> {
    let (message, _) = Message::from_string(armored).unwrap();
    let Message::Encrypted { esk, .. } = message else {
        panic!("not an encrypted message")
    };
    esk.iter()
        .map(|e| match e {
            Esk::PublicKeyEncryptedSessionKey(p) => p.algorithm().unwrap(),
            Esk::SymKeyEncryptedSessionKey(_) => panic!("a password session key"),
        })
        .collect()
}

fn request(host: &HostKey) -> Request {
    Request::build()
        .v(1)
        .host(host.fingerprint().to_string())
        .token("losos_pat_00000000_0000000000000000000000000000000000000000".into())
        .method("GET".into())
        .path("/api/state".into())
        .ts(crate::now_secs())
        .nonce("0123456789abcdef0123456789abcdef".into())
        .body(serde_json::Value::Null)
        .done()
}

#[test]
fn a_call_is_sealed_to_the_post_quantum_subkey_alone() {
    let host = HostKey::generate("LosOS box test").unwrap();
    assert!(HybridSubkey::present(host.secret()));
    let owner = HostKey::generate("Owner").unwrap();
    let user = UserKey::from_armored(&owner.armored_secret().unwrap()).unwrap();
    let unlocked = user.unlock("").unwrap();
    let server = SeededKey::from_armored(host.armored_public()).unwrap();
    let sealed = seal_call(&unlocked, &server, &request(&host)).unwrap();
    assert_eq!(session_keys(&sealed), [PublicKeyAlgorithm::MlKem768X25519]);
    let ring = Keyring::parse(owner.armored_public()).unwrap();
    let opened = open(
        &host,
        &ring,
        sealed.as_bytes(),
        &Replay::default(),
        crate::now_secs(),
    );
    assert_eq!(*opened.unwrap().signer().fingerprint(), owner.fingerprint());
}

#[test]
fn a_key_without_one_is_still_sealed_to() {
    let old = HostKey::from_secret(classical("LosOS box old")).unwrap();
    let server = SeededKey::from_armored(old.armored_public()).unwrap();
    let subs = server.sealing_subkeys();
    assert_eq!(subs.len(), 1);
    assert_eq!(subs[0].key.algorithm(), PublicKeyAlgorithm::ECDH);
}

#[test]
fn an_old_host_key_gains_the_subkey_under_the_same_fingerprint() {
    let dir = std::env::temp_dir().join(format!("losos-pq-{}", std::process::id()));
    let path = dir.join("host.asc");
    let old = HostKey::from_secret(classical("LosOS box old")).unwrap();
    write_private(&path, old.armored_secret().unwrap().as_bytes()).unwrap();

    let upgraded = HostKey::load_or_create(&path, "unused").unwrap();
    assert_eq!(upgraded.fingerprint(), old.fingerprint());
    assert!(HybridSubkey::present(upgraded.secret()));
    let written = std::fs::read_to_string(&path).unwrap();
    assert_eq!(written, upgraded.armored_secret().unwrap());

    let again = HostKey::load_or_create(&path, "unused").unwrap();
    assert_eq!(std::fs::read_to_string(&path).unwrap(), written);
    assert_eq!(again.secret().secret_subkeys.len(), 2);
    std::fs::remove_dir_all(dir).unwrap();
}
