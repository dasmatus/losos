//! The two ceremonies against a software key, and what each check
//! refuses.

use super::assert::Asserted;
use super::authenticator::SoftKey;
use super::cose::CoseKey;
use super::options::{Holder, Options};
use super::party::Party;
use super::register::Registration;
use super::wire::Credential;
use crate::ring_crypto::RingCrypto;
use serde_json::Value;

fn party() -> Party {
    Party::of("box.local").expect("a name")
}

fn holder() -> Holder<'static> {
    Holder::build()
        .handle(b"0123456789abcdef")
        .name("eva")
        .display_name("Eva")
        .done()
}

fn registered(key: &mut SoftKey) -> super::register::NewKey {
    let options = Options::create(&party(), &holder(), b"challenge-one", &[]);
    let reply = key.create(&options, "https://box.local");
    let reply: Credential<_> = serde_json::from_value(reply).expect("shape");
    Registration::check(&party(), &reply).expect("a good key")
}

fn asserted(key: &mut SoftKey, origin: &str) -> Asserted {
    let options = Options::get(&party(), b"challenge-two", std::slice::from_ref(key.id()));
    let reply: Credential<_> = serde_json::from_value(key.get(&options, origin)).expect("shape");
    Asserted::read(&party(), &reply).expect("read")
}

#[test]
fn a_new_key_is_taken_with_its_challenge() {
    let mut key = SoftKey::new();
    let new = registered(&mut key);
    assert_eq!(*new.challenge(), b"challenge-one");
    assert_eq!(*new.id(), *key.id());
    assert!(CoseKey::parse(new.cose()).is_some());
    assert_eq!(*key.handle(), b"0123456789abcdef");
}

#[test]
fn a_new_key_is_asked_to_unlock_chat_too() {
    let options = Options::create(&party(), &holder(), b"c", &[]);
    assert_eq!(
        options["publicKey"]["extensions"],
        serde_json::json!({ "prf": {} })
    );
}

#[test]
fn a_key_made_for_another_name_or_page_is_refused() {
    let mut key = SoftKey::new();
    let options = Options::create(&party(), &holder(), b"c", &[]);
    let from_elsewhere = key.create(&options, "https://evil.example");
    let reply: Credential<_> = serde_json::from_value(from_elsewhere).expect("shape");
    assert!(Registration::check(&party(), &reply).is_none());
    let mut other: Value = options.clone();
    other["publicKey"]["rp"]["id"] = "other.local".into();
    let wrong_party = key.create(&other, "https://box.local");
    let reply: Credential<_> = serde_json::from_value(wrong_party).expect("shape");
    assert!(Registration::check(&party(), &reply).is_none());
}

#[test]
fn a_signature_passes_once_per_counter() {
    let mut key = SoftKey::new();
    let new = registered(&mut key);
    let first = asserted(&mut key, "https://box.local");
    assert_eq!(*first.challenge(), b"challenge-two");
    assert_eq!(
        first.user_handle().as_deref(),
        Some(&b"0123456789abcdef"[..])
    );
    let count = first
        .verify(&RingCrypto, &party(), new.cose(), 0, true)
        .expect("signed");
    assert_eq!(count, 1);
    assert_eq!(
        first.verify(&RingCrypto, &party(), new.cose(), count, false),
        None,
        "a replay"
    );
    let second = asserted(&mut key, "https://box.local");
    assert_eq!(
        second.verify(&RingCrypto, &party(), new.cose(), count, false),
        Some(2)
    );
}

#[test]
fn another_key_or_page_or_an_unchecked_person_is_refused() {
    let mut key = SoftKey::new();
    let new = registered(&mut key);
    let mut stranger = SoftKey::new();
    let stranger_cose = stranger.cose();
    let signed = asserted(&mut key, "https://box.local");
    assert_eq!(
        signed.verify(&RingCrypto, &party(), &stranger_cose, 0, false),
        None
    );
    let options = Options::get(&party(), b"c", &[]);
    let from_elsewhere = key.get(&options, "https://evil.example");
    let reply: Credential<_> = serde_json::from_value(from_elsewhere).expect("shape");
    assert!(Asserted::read(&party(), &reply).is_none());
    stranger.set_checks_person(false);
    let _ = registered(&mut stranger);
    let lax = asserted(&mut stranger, "https://box.local");
    assert_eq!(
        lax.verify(&RingCrypto, &party(), &stranger_cose, 0, true),
        None
    );
    assert_eq!(
        lax.verify(&RingCrypto, &party(), &stranger_cose, 0, false),
        Some(1)
    );
    assert_eq!(
        signed.verify(&RingCrypto, &party(), new.cose(), 0, false),
        Some(1)
    );
}
