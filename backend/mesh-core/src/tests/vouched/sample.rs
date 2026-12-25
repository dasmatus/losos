//! An assertion to change and sign.

use alloc::collections::BTreeMap;
use alloc::string::{String, ToString as _};
use alloc::vec;

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use ed25519_dalek::{Signer as _, SigningKey};

use crate::vouched::Claims;

pub(super) fn key_pair() -> (SigningKey, [u8; 32]) {
    let pair = SigningKey::from_bytes(&[7_u8; 32]);
    let public = pair.verifying_key().to_bytes();
    (pair, public)
}

pub(super) fn signed(claims: &Claims, pair: &SigningKey) -> String {
    let payload = serde_json::to_vec(claims).unwrap();
    let signature = STANDARD.encode(pair.sign(&payload).to_bytes());
    serde_json::json!({ "claims": claims, "signature": signature }).to_string()
}

pub(super) fn claims() -> Claims {
    Claims::build()
        .issuer("home.example".into())
        .subject("@eva:home.example".into())
        .display_name("Eva".into())
        .email("eva@example.com".into())
        .groups(vec!["losos-storage".into(), "losos-viewers".into()])
        .sequence(4)
        .expires_at(2_000)
        .preferences(BTreeMap::from([("theme".into(), "dark".into())]))
        .done()
}
