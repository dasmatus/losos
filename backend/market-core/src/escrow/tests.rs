//! The two keys, and which decisions they sign.

use super::*;
use std::string::{String, ToString};
use std::vec::Vec;
use std::{format, vec};

use ed25519_dalek::Signer as _;
use k256::ecdsa::{RecoveryId, Signature, VerifyingKey};
use serde_json::{json, Value};

mod solana;

fn keys() -> Keys {
    Keys::from_seed(&[7u8; 32]).unwrap()
}

fn recover(digest: &[u8; 32], sig: &str) -> String {
    let raw = Hex::decode(sig).unwrap();
    assert_eq!(raw.len(), 65);
    let s = Signature::from_slice(&raw[..64]).unwrap();
    assert_eq!(s, s.normalize_s(), "s is low");
    assert!(raw[64] == 27 || raw[64] == 28);
    let id = RecoveryId::from_byte(raw[64] - 27).unwrap();
    let key = VerifyingKey::recover_from_prehash(digest, &s, id).unwrap();
    let point = key.to_sec1_point(false);
    format!(
        "0x{}",
        Hex::encode(&EvmDecision::keccak(&point.as_bytes()[1..])[12..])
    )
}

#[test]
fn the_digest_is_the_contracts() {
    // The same value the registrar's test pins, made with `cast` from the
    // contract's domain and type strings.
    let escrow: [u8; 20] = Hex::decode("0x5615dEB798BB3E4dFa0139dFa1b3D433Cc23b72f")
        .unwrap()
        .try_into()
        .unwrap();
    assert_eq!(
        Hex::encode(
            &EvmDecision::build()
                .chain_id(31337)
                .escrow(escrow)
                .deposit(1)
                .refund(0)
                .done()
                .digest()
        ),
        "133d6c0eebdd8695575a8241a3a36bfa091c7648e7e52111382e2188233b7e21"
    );
}

#[test]
fn the_keys_are_the_secrets_own_and_differ_by_family() {
    let a = keys();
    let b = Keys::from_seed(&[7u8; 32]).unwrap();
    assert_eq!(a.evm_address(), b.evm_address());
    assert_eq!(a.solana_address(), b.solana_address());
    let c = Keys::from_seed(&[8u8; 32]).unwrap();
    assert_ne!(a.evm_address(), c.evm_address());
    assert_ne!(a.solana_address(), c.solana_address());
    assert!(a.evm_address().starts_with("0x") && a.evm_address().len() == 42);
    assert_eq!(Base58::key(&a.solana_address()).map(|k| k.len()), Some(32));
    let text = "07".repeat(32);
    assert_eq!(
        Keys::from_hex(&format!("{text}\n")).unwrap().evm_address(),
        a.evm_address()
    );
    assert!(Keys::from_hex("07").is_err());
}

#[test]
fn the_evm_address_of_a_secret_never_changes() {
    // Worked out apart from this crate: money already sits at such addresses.
    assert_eq!(
        keys().evm_address(),
        "0x757144330a5a55620b9ee4cdfe373f020a8d7151"
    );
}

fn decision(refund: u64, order: Option<&str>) -> Value {
    let mut d = json!({
        "network": "base-sepolia",
        "family": "evm",
        "chainId": 84532,
        "escrow": "0x5615deb798bb3e4dfa0139dfa1b3d433cc23b72f",
        "deposit": 3,
        "side": if refund == 0 { "seller" } else { "buyer" },
        "step": "release",
        "refund": refund.to_string(),
        "gross": "2000000",
    });
    if let Some(o) = order {
        d["orderId"] = json!(o);
    }
    d
}

#[test]
fn a_box_signs_only_what_pays_its_owner() {
    let k = keys();
    let mine = Mine::new(vec!["ord_bought".into()], vec!["ord_sold".into()]);
    // A release of its own sale, and a refund or split of its purchase.
    let body = k.sign(&decision(0, Some("ord_sold")), &mine).unwrap();
    let escrow: [u8; 20] = Hex::decode("0x5615deb798bb3e4dfa0139dfa1b3d433cc23b72f")
        .unwrap()
        .try_into()
        .unwrap();
    assert_eq!(
        recover(
            &EvmDecision::build()
                .chain_id(84532)
                .escrow(escrow)
                .deposit(3)
                .refund(0)
                .done()
                .digest(),
            body["signature"].as_str().unwrap()
        ),
        k.evm_address()
    );
    assert_eq!(body["deposit"], 3);
    assert!(k
        .sign(&decision(2_000_000, Some("ord_bought")), &mine)
        .is_ok());
    assert!(k
        .sign(&decision(500_000, Some("ord_bought")), &mine)
        .is_ok());
    // Never a release of what it bought, nor a refund of what it sold.
    assert!(k.sign(&decision(0, Some("ord_bought")), &mine).is_err());
    assert!(k.sign(&decision(500_000, Some("ord_sold")), &mine).is_err());
    assert!(k.sign(&decision(0, Some("ord_someone")), &mine).is_err());
    // A stray goes back whole or not at all.
    assert!(k.sign(&decision(2_000_000, None), &mine).is_ok());
    assert!(k.sign(&decision(1, None), &mine).is_err());
    assert!(k.sign(&decision(0, None), &mine).is_err());
    // More back than was paid is no decision.
    assert!(k
        .sign(&decision(3_000_000, Some("ord_bought")), &mine)
        .is_err());
}

#[test]
fn an_invoice_must_name_this_box_as_the_buyer() {
    let k = keys();
    let good = json!({ "chains": [
        { "network": "base-sepolia", "buyer_box": k.evm_address().to_uppercase().replace("0X", "0x") },
        { "network": "solana-devnet", "buyer_box": k.solana_address() },
        { "network": "base", "pay": null },
    ]});
    assert!(k.check_invoice(&good).is_ok());
    let bad = json!({ "chains": [
        { "network": "base-sepolia", "buyer_box": "0x00000000000000000000000000000000000000b1" },
    ]});
    assert!(k.check_invoice(&bad).is_err());
    assert!(k.check_invoice(&json!({})).is_ok());
}

#[test]
fn base58_round_trips_a_key() {
    for key in [[0u8; 32], [1u8; 32], [255u8; 32]] {
        assert_eq!(Base58::key(&Base58::encode(&key)), Some(key));
    }
    assert_eq!(Base58::key("0OIl"), None);
}
