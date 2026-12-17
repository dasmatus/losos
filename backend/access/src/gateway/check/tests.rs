use super::*;
use crate::gateway::passport::tests::{armored_public, owner_key, sign, statement};
use crate::gateway::tpm::tests::vectors;
use ed25519_dalek::Signer;

fn gateway_url() -> &'static str {
    "http://gw.local:8080"
}

fn test_nonce() -> &'static str {
    "00112233445566778899aabbccddeeff"
}

fn tls_key() -> &'static str {
    "q83vEjRWeJCrze8SNFZ4kKvN7xI0VniQq83vEjRWeJA="
}

fn base_address() -> &'static str {
    "0x52908400098527886E0F7030069857D2E4169EE7"
}

fn ours() -> BTreeMap<String, String> {
    BTreeMap::from([(
        "base".to_string(),
        "0x1111111111111111111111111111111111111111".to_string(),
    )])
}

fn anchors() -> Anchors {
    Anchors {
        tpm_roots: vec![ekcert::parse(&hex::decode(vectors::CA_CERT).unwrap()).unwrap()],
        tpm_intermediates: vec![],
        images: vec![],
        payouts: ours(),
    }
}

fn hello(edge: &ed25519_dalek::SigningKey, losos: BTreeMap<String, String>) -> Hello {
    let key = owner_key("Ada Gateway <ada@example.net>");
    let text = statement(gateway_url(), &hex::encode(edge.verifying_key().as_bytes())).render();
    let settings = Settings {
        version: 1,
        passport: PassportFields {
            signature: sign(&key, &text),
            key: armored_public(&key),
            statement: text,
        },
        fees: Fees {
            losos_bps: 200,
            owner_bps: 200,
            losos,
        },
        edge: EdgeSettings::default(),
    };
    Hello {
        settings: serde_json::to_string(&settings).unwrap(),
        tls_key: tls_key().into(),
        nonce_signature: hex::encode(
            edge.sign(nonce_message(test_nonce(), tls_key()).as_bytes())
                .to_bytes(),
        ),
        tpm: TpmIdentity {
            ek_public: vectors::EK_PUB.into(),
            ek_cert: base64::engine::general_purpose::STANDARD
                .encode(hex::decode(vectors::EK_CERT).unwrap()),
            ek_chain: vec![],
            ak_public: vectors::AK_PUB.into(),
        },
    }
}

fn edge_key() -> ed25519_dalek::SigningKey {
    ed25519_dalek::SigningKey::from_bytes(&[9; 32])
}

mod introduce;
mod quote;
