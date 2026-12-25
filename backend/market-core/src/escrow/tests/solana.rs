//! Solana signatures: the program's message, and the same bytes ring made
//! before ed25519-dalek took over.

use ring::signature::{Ed25519KeyPair, KeyPair as _, UnparsedPublicKey, ED25519};

use super::*;

/// The bytes of a base58 text of any length.
fn signature(text: &str) -> Vec<u8> {
    let mut bytes: Vec<u8> = Vec::new();
    for c in text.bytes() {
        let mut carry = u32::from(Base58::digit(c).unwrap());
        for b in &mut bytes {
            carry += u32::from(*b) * 58;
            *b = (carry & 0xff) as u8;
            carry >>= 8;
        }
        while carry > 0 {
            bytes.push((carry & 0xff) as u8);
            carry >>= 8;
        }
    }
    bytes.reverse();
    bytes
}

#[test]
fn a_solana_decision_signs_the_programs_message() {
    let k = keys();
    let account = Base58::encode(&[4u8; 32]);
    let d = json!({
        "network": "solana-devnet",
        "family": "solana",
        "escrow": "Esc",
        "account": account,
        "side": "buyer",
        "step": "refund",
        "refund": "40",
        "gross": "40",
        "orderId": "ord_bought",
    });
    let mine = Mine {
        purchases: vec!["ord_bought".into()],
        sales: vec![],
    };
    let body = k.sign(&d, &mine).unwrap();
    assert_eq!(body["account"], account.as_str());
    let sig = signature(body["signature"].as_str().unwrap());
    let public = UnparsedPublicKey::new(&ED25519, Base58::key(&k.solana_address()).unwrap());
    assert!(public
        .verify(&Decision::solana(&[4u8; 32], 40), &sig)
        .is_ok());
}

/// A box that updates keeps its Solana address, and signs as before.
#[test]
fn the_solana_key_and_signature_are_the_ones_ring_makes() {
    for seed in [[0u8; 32], [7u8; 32], [255u8; 32]] {
        let mut hash = ring::digest::Context::new(&ring::digest::SHA256);
        hash.update(b"losos escrow solana v1");
        hash.update(&seed);
        let old = Ed25519KeyPair::from_seed_unchecked(hash.finish().as_ref()).unwrap();
        let new = Keys::from_seed(&seed).unwrap();
        assert_eq!(
            new.solana.verifying_key().as_bytes(),
            old.public_key().as_ref()
        );
        let message = Decision::solana(&seed, 40);
        assert_eq!(
            new.solana.sign(&message).to_bytes(),
            old.sign(&message).as_ref()
        );
    }
}
