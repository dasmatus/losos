use alloc::{collections::BTreeMap, format, string::String, string::ToString, vec};

use base64::{engine::general_purpose::STANDARD, Engine};
use ed25519_dalek::Signer;
use sha2::{Digest, Sha256};

use super::*;
use crate::gateway::ekcert::EkCert;
use crate::gateway::passport::{Owner, Statement};
use crate::gateway::tpm::{Credential, Pcr};
use crate::gateway::tpm_answers::TpmAnswers;
use crate::gateway::tpm_keys::TpmKeys;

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
    Anchors::build()
        .tpm_roots(vec![EkCert::parse(&TpmKeys::CaCert.bytes()).unwrap()])
        .tpm_intermediates(vec![])
        .images(vec![])
        .payouts(ours())
        .done()
}

fn hello(edge: &ed25519_dalek::SigningKey, losos: BTreeMap<String, String>) -> Hello {
    let text = Statement::build()
        .url(gateway_url().into())
        .edge_key(hex::encode(edge.verifying_key().as_bytes()))
        .owner_payouts(BTreeMap::from([(
            "base".to_string(),
            base_address().to_string(),
        )]))
        .not_after(2_000_000_000)
        .done()
        .render();
    let settings = Settings::build()
        .version(1)
        .passport(
            PassportFields::build()
                .signature(String::new())
                .key(String::new())
                .statement(text)
                .done(),
        )
        .fees(
            Fees::build()
                .losos_bps(200)
                .owner_bps(200)
                .losos(losos)
                .done(),
        )
        .edge(EdgeSettings::default())
        .done();
    Hello::build()
        .settings(serde_json::to_string(&settings).unwrap())
        .tls_key(tls_key().into())
        .nonce_signature(hex::encode(
            edge.sign(Hello::nonce_message(test_nonce(), tls_key()).as_bytes())
                .to_bytes(),
        ))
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

fn edge_key() -> ed25519_dalek::SigningKey {
    ed25519_dalek::SigningKey::from_bytes(&[9; 32])
}

/// [`Introduced::check`] for a passport whose signature holds: checking that
/// one is `losos-access`'s, with rPGP.
fn introduce(
    url: &str,
    nonce: &str,
    hello: &Hello,
    anchors: &Anchors,
) -> Result<Introduced, Refusal> {
    Introduced::check(Asked::new(url, nonce), hello, anchors, |passport| {
        let owner = Owner::new("AB12".into(), "Ada Gateway <ada@example.net>".into());
        Ok((Statement::parse(passport.statement())?, owner))
    })
}

mod booted;
mod introduce;
mod quote;
