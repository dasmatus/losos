use super::*;
use crate::gateway::passport::tests::{armored_public, owner_key, sign, statement};
use crate::gateway::passport::PassportError;
use base64::{engine::general_purpose::STANDARD, Engine};
use ed25519_dalek::{Signer, SigningKey};
use tpm_keys::TpmKeys;

/// The TPM values the core's own tests use.
#[path = "../../../../access-core/src/gateway/testdata/tpm_keys.rs"]
mod tpm_keys;

fn ours() -> BTreeMap<String, String> {
    let address = "0x1111111111111111111111111111111111111111";
    BTreeMap::from([("base".to_string(), address.to_string())])
}

fn hello(url: &str, nonce: &str) -> Hello {
    let edge = SigningKey::from_bytes(&[9; 32]);
    let tls_key = "q83vEjRWeJCrze8SNFZ4kKvN7xI0VniQq83vEjRWeJA=";
    let key = owner_key("Ada Gateway <ada@example.net>");
    let text = statement(url, &hex::encode(edge.verifying_key().as_bytes())).render();
    let settings = Settings::build()
        .version(1)
        .passport(
            PassportFields::build()
                .signature(sign(&key, &text))
                .key(armored_public(&key))
                .statement(text)
                .done(),
        )
        .fees(
            Fees::build()
                .losos_bps(LOSOS_BPS)
                .owner_bps(OWNER_BPS)
                .losos(ours())
                .done(),
        )
        .edge(EdgeSettings::default())
        .done();
    let signed = edge.sign(nonce_message(nonce, tls_key).as_bytes());
    Hello::build()
        .settings(serde_json::to_string(&settings).unwrap())
        .tls_key(tls_key.into())
        .nonce_signature(hex::encode(signed.to_bytes()))
        .tpm(
            TpmIdentity::build()
                .ek_public(TpmKeys::EkPub.hex().into())
                .ek_cert(STANDARD.encode(TpmKeys::EkCert.bytes()))
                .ek_chain(vec![])
                .ak_public(TpmKeys::AkPub.hex().into())
                .done(),
        )
        .done()
}

/// The rest of the check is the core's to test; this is the owner's `OpenPGP`
/// signature in its place there.
#[test]
fn a_gateway_is_introduced_by_the_owner_who_signed_its_passport() {
    let (url, nonce) = ("http://gw.local:8080", "00112233445566778899aabbccddeeff");
    let anchors = Anchors::default()
        .with_tpm_roots(vec![crate::gateway::ekcert::parse(
            &TpmKeys::CaCert.bytes(),
        )
        .unwrap()])
        .with_payouts(ours());
    let honest = hello(url, nonce);
    let intro = introduce(url, nonce, &honest, &anchors, 1_800_000_000).unwrap();
    assert_eq!(*intro.owner().user_id(), "Ada Gateway <ada@example.net>");
    assert!(challenge(&intro, nonce, &mut rand::rng()).is_ok());

    let late = introduce(url, nonce, &honest, &anchors, 2_000_000_000).unwrap_err();
    assert_eq!(late, Refusal::Passport(PassportError::Expired));

    // Another passport under the same signature.
    let mut forged = honest.clone();
    forged.set_settings(honest.settings().replace("0x5290", "0x5291"));
    let refused = introduce(url, nonce, &forged, &anchors, 1_800_000_000).unwrap_err();
    assert_eq!(refused, Refusal::Passport(PassportError::Signature));
}
