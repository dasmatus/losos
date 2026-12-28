//! A vouched assertion carries identity facts, never secrets or a password.

use alloc::collections::BTreeMap;
use alloc::string::{String, ToString as _};
use alloc::vec;

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use ed25519_dalek::SigningKey;

use crate::vouched::{Assertion, Existing, IssuerKeys, Refusal, Word};

mod sample;
use sample::{claims, key_pair, signed};

#[test]
fn a_current_signed_assertion_validates_and_carries_preferences() {
    let (pair, public) = key_pair();
    let claims = claims();
    let wire = signed(&claims, &pair);

    let checked = Assertion::verify(&wire, &public, 1_000).unwrap();
    assert_eq!(*checked.claims().subject(), "@eva:home.example");
    assert_eq!(
        checked
            .claims()
            .preferences()
            .get("theme")
            .map(String::as_str),
        Some("dark")
    );
    assert_eq!(Word::Header.as_str(), "x-losos-vouched-assertion");
}

#[test]
fn a_signature_from_another_issuer_key_is_refused() {
    let (pair, _) = key_pair();
    let other = SigningKey::from_bytes(&[9_u8; 32]);
    let wire = signed(&claims(), &pair);
    let wrong = other.verifying_key().to_bytes();

    assert_eq!(
        Assertion::verify(&wire, &wrong, 1_000),
        Err(Refusal::Signature)
    );
}

#[test]
fn an_expired_assertion_is_refused() {
    let (pair, public) = key_pair();
    let wire = signed(&claims(), &pair);

    assert_eq!(
        Assertion::verify(&wire, &public, 2_001),
        Err(Refusal::Expired)
    );
}

#[test]
fn a_subject_from_another_server_is_refused() {
    let (pair, public) = key_pair();
    let mut bad = claims();
    bad.set_subject("@eva:elsewhere.example".into());
    let wire = signed(&bad, &pair);

    assert_eq!(
        Assertion::verify(&wire, &public, 1_000),
        Err(Refusal::Issuer)
    );
}

#[test]
fn a_stale_assertion_cannot_restore_removed_groups() {
    let (pair, public) = key_pair();
    let mut old = claims();
    old.set_sequence(3);
    let wire = signed(&old, &pair);
    let existing = BTreeMap::from([(
        "eva".to_string(),
        Existing::build()
            .groups(vec!["losos-backup".to_string()])
            .sequence(4)
            .disabled(false)
            .done(),
    )]);

    assert_eq!(
        Assertion::verify_with_existing(&wire, &public, 1_000, &existing),
        Err(Refusal::Stale)
    );
}

#[test]
fn an_owner_name_is_not_a_federated_account() {
    let (pair, public) = key_pair();
    let mut bad = claims();
    bad.set_subject("@losos-owner:home.example".into());
    let wire = signed(&bad, &pair);

    assert_eq!(
        Assertion::verify(&wire, &public, 1_000),
        Err(Refusal::Owner)
    );
}

#[test]
fn a_reserved_name_is_not_a_federated_account() {
    let (pair, public) = key_pair();
    let mut bad = claims();
    bad.set_subject("@notshared:home.example".into());
    let wire = signed(&bad, &pair);

    assert_eq!(
        Assertion::verify(&wire, &public, 1_000),
        Err(Refusal::Reserved)
    );
}

#[test]
fn taking_the_last_administrator_away_is_refused() {
    let (pair, public) = key_pair();
    let wire = signed(&claims(), &pair);
    let existing = BTreeMap::from([(
        "eva".to_string(),
        Existing::build()
            .groups(vec!["losos-admins".to_string()])
            .sequence(1)
            .disabled(false)
            .done(),
    )]);

    assert_eq!(
        Assertion::verify_with_existing(&wire, &public, 1_000, &existing),
        Err(Refusal::LastAdmin)
    );
}

#[test]
fn an_admin_group_from_an_issuer_is_refused() {
    let (pair, public) = key_pair();
    let mut bad = claims();
    bad.set_groups(vec!["losos-admins".into()]);
    let wire = signed(&bad, &pair);

    assert_eq!(
        Assertion::verify(&wire, &public, 1_000),
        Err(Refusal::Group)
    );
}

#[test]
fn an_assertion_never_contains_a_password_hash_or_token() {
    let (pair, _) = key_pair();
    let good = claims();
    let wire = signed(&good, &pair);
    assert!(!wire.contains("password"));
    assert_eq!(good.local_name(1_000), Ok("eva".to_string()));

    let mut smuggled = serde_json::to_value(&good).unwrap();
    smuggled["password"] = serde_json::json!("$argon2id$...");
    let raw = smuggled.to_string();
    let (_, public) = key_pair();
    assert_eq!(
        Assertion::verify(&raw, &public, 1_000),
        Err(Refusal::Format)
    );
}

#[test]
fn issuer_keys_are_32_bytes_of_base64() {
    let (_, public) = key_pair();
    let doc = serde_json::json!({ "home.example": STANDARD.encode(public) }).to_string();
    let keys = IssuerKeys::from_json(&doc).unwrap();
    assert_eq!(keys.get("home.example"), Some(&public[..]));
    assert_eq!(keys.get("other.example"), None);
    for bad in [
        "[]",
        r#"{"home.example":"AAAA"}"#,
        r#"{"home.example":"?"}"#,
    ] {
        assert_eq!(IssuerKeys::from_json(bad), Err(Refusal::Format), "{bad}");
    }
}
