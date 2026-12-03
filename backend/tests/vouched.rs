//! A vouched assertion carries identity facts, never secrets or a password.
//!
//! These tests are the contract for the pure validator: a receiving box can
//! check an assertion before it opens the people file at all.

use std::collections::BTreeMap;

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use losos_ctl::vouched::{
    validate, verify, verify_with_existing, Claims, Existing, Refusal, VOUCHED_HEADER,
};
use ring::signature::KeyPair;

fn key_pair() -> (ring::signature::Ed25519KeyPair, Vec<u8>) {
    let seed = [7_u8; 32];
    let pair = ring::signature::Ed25519KeyPair::from_seed_unchecked(&seed).unwrap();
    let public = pair.public_key().as_ref().to_vec();
    (pair, public)
}

fn signed(claims: &Claims, pair: &ring::signature::Ed25519KeyPair) -> String {
    let payload = serde_json::to_vec(claims).unwrap();
    let signature = pair.sign(&payload);
    format!(
        "{}",
        serde_json::json!({
            "claims": claims,
            "signature": STANDARD.encode(signature.as_ref()),
        })
    )
}

fn claims() -> Claims {
    Claims {
        issuer: "home.example".into(),
        subject: "@eva:home.example".into(),
        display_name: "Eva".into(),
        email: "eva@example.com".into(),
        groups: vec!["losos-storage".into(), "losos-viewers".into()],
        sequence: 4,
        expires_at: 2_000,
        preferences: BTreeMap::from([("theme".into(), "dark".into())]),
    }
}

#[test]
fn a_current_signed_assertion_validates_and_carries_preferences() {
    let (pair, public) = key_pair();
    let claims = claims();
    let wire = signed(&claims, &pair);

    let checked = verify(&wire, &public, 1_000).unwrap();
    assert_eq!(checked.claims.subject, "@eva:home.example");
    assert_eq!(
        checked.claims.preferences.get("theme").map(String::as_str),
        Some("dark")
    );
    assert_eq!(VOUCHED_HEADER, "x-losos-vouched-assertion");
}

#[test]
fn a_signature_from_another_issuer_key_is_refused() {
    let (pair, _) = key_pair();
    let other = ring::signature::Ed25519KeyPair::from_seed_unchecked(&[9_u8; 32]).unwrap();
    let wire = signed(&claims(), &pair);
    let wrong = other.public_key().as_ref().to_vec();

    assert_eq!(verify(&wire, &wrong, 1_000), Err(Refusal::Signature));
}

#[test]
fn an_expired_assertion_is_refused() {
    let (pair, public) = key_pair();
    let wire = signed(&claims(), &pair);

    assert_eq!(verify(&wire, &public, 2_001), Err(Refusal::Expired));
}

#[test]
fn a_subject_from_another_server_is_refused() {
    let (pair, public) = key_pair();
    let mut bad = claims();
    bad.subject = "@eva:elsewhere.example".into();
    let wire = signed(&bad, &pair);

    assert_eq!(verify(&wire, &public, 1_000), Err(Refusal::Issuer));
}

#[test]
fn a_stale_assertion_cannot_restore_removed_groups() {
    let (pair, public) = key_pair();
    let mut old = claims();
    old.sequence = 3;
    let wire = signed(&old, &pair);
    let existing = BTreeMap::from([(
        "eva".to_string(),
        Existing {
            groups: vec!["losos-backup".to_string()],
            sequence: 4,
            disabled: false,
        },
    )]);

    assert_eq!(
        verify_with_existing(&wire, &public, 1_000, &existing),
        Err(Refusal::Stale)
    );
}

#[test]
fn an_owner_name_is_not_a_federated_account() {
    let (pair, public) = key_pair();
    let mut bad = claims();
    bad.subject = "@losos-owner:home.example".into();
    let wire = signed(&bad, &pair);

    assert_eq!(verify(&wire, &public, 1_000), Err(Refusal::Owner));
}

#[test]
fn a_reserved_name_is_not_a_federated_account() {
    let (pair, public) = key_pair();
    let mut bad = claims();
    bad.subject = "@notshared:home.example".into();
    let wire = signed(&bad, &pair);

    assert_eq!(verify(&wire, &public, 1_000), Err(Refusal::Reserved));
}

#[test]
fn taking_the_last_administrator_away_is_refused() {
    let (pair, public) = key_pair();
    let wire = signed(&claims(), &pair);
    let existing = BTreeMap::from([(
        "eva".to_string(),
        Existing {
            groups: vec!["losos-admins".to_string()],
            sequence: 1,
            disabled: false,
        },
    )]);

    assert_eq!(
        verify_with_existing(&wire, &public, 1_000, &existing),
        Err(Refusal::LastAdmin)
    );
}

#[test]
fn an_admin_group_from_an_issuer_is_refused() {
    let (pair, public) = key_pair();
    let mut bad = claims();
    bad.groups = vec!["losos-admins".into()];
    let wire = signed(&bad, &pair);

    assert_eq!(verify(&wire, &public, 1_000), Err(Refusal::Group));
}

#[test]
fn an_assertion_never_contains_a_password_hash_or_token() {
    let (pair, _) = key_pair();
    let good = claims();
    let wire = signed(&good, &pair);
    assert!(!wire.contains("password"));
    assert_eq!(validate(&good, 1_000), Ok("eva".to_string()));

    let mut smuggled = serde_json::to_value(&good).unwrap();
    smuggled["password"] = serde_json::json!("$argon2id$...");
    let raw = smuggled.to_string();
    let (_, public) = key_pair();
    assert_eq!(verify(&raw, &public, 1_000), Err(Refusal::Format));
}
