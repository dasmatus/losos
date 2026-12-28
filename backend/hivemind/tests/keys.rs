//! The hybrid keys and the sign-in grant.

use losos_hivemind::hybrid::{Grant, KemSecret, KeyWrap, SessionLevel, Signer};
use losos_hivemind::Error;

struct Fixture;

impl Fixture {
    fn grant(wrap: Option<KeyWrap>) -> Grant {
        Grant::build()
            .person("ada".to_string())
            .home(1)
            .candidate(2)
            .groups(vec!["losos-owner".to_string()])
            .issued(1_000)
            .expires(1_060)
            .nonce([9u8; 32])
            .level(SessionLevel::SecondStep)
            .key_wrap(wrap)
            .done()
    }
}

#[test]
fn both_sides_of_the_kem_agree() {
    let secret = KemSecret::generate().expect("key");
    let (ct, sent) = secret
        .public()
        .expect("public")
        .encapsulate()
        .expect("encap");
    assert_eq!(secret.decapsulate(&ct).expect("decap"), sent);
    let other = KemSecret::generate().expect("key");
    assert_ne!(other.decapsulate(&ct).ok(), Some(sent));
}

#[test]
fn a_changed_kem_half_changes_the_secret() {
    let secret = KemSecret::generate().expect("key");
    let (mut ct, sent) = secret
        .public()
        .expect("public")
        .encapsulate()
        .expect("encap");
    ct.mlkem_mut()[0] ^= 1;
    assert_ne!(secret.decapsulate(&ct).ok(), Some(sent));
}

#[test]
fn a_wrapped_key_opens_only_for_its_box() {
    let candidate = KemSecret::generate().expect("key");
    let wrap = KeyWrap::to(&candidate.public().expect("public"), &[5u8; 32]).expect("wrap");
    assert_eq!(wrap.open(&candidate), Ok([5u8; 32]));
    let other = KemSecret::generate().expect("key");
    assert_eq!(wrap.open(&other), Err(Error::Unsealed));
}

#[test]
fn signatures_need_both_halves() {
    let signer = Signer::generate().expect("key");
    let public = signer.public();
    let mut sig = signer.sign(b"head").expect("sign");
    assert_eq!(public.verify(b"head", &sig), Ok(()));
    assert_eq!(public.verify(b"tail", &sig), Err(Error::WrongId));
    let other = Signer::generate()
        .expect("key")
        .sign(b"head")
        .expect("sign");
    sig.set_mldsa(other.into_mldsa());
    assert_eq!(public.verify(b"head", &sig), Err(Error::WrongId));
}

#[test]
fn a_seed_gives_the_same_keys_every_time() {
    let a = Signer::from_seed(&[4u8; 32]).expect("seed");
    let b = Signer::from_seed(&[4u8; 32]).expect("seed");
    assert_eq!(a.public(), b.public());
    assert_ne!(
        Signer::from_seed(&[5u8; 32]).expect("seed").public(),
        a.public()
    );
    let sig = a.sign(b"head").expect("sign");
    assert_eq!(b.public().verify(b"head", &sig), Ok(()));
}

#[test]
fn a_signer_survives_being_kept() {
    let signer = Signer::generate().expect("key");
    let (ecdsa, mldsa) = signer.to_pkcs8().expect("export");
    let again = Signer::from_pkcs8(&ecdsa, &mldsa).expect("import");
    assert_eq!(again.public(), signer.public());
}

#[test]
fn a_grant_carries_the_key_to_its_candidate_only() {
    let home = Signer::generate().expect("key");
    let session = KemSecret::generate().expect("key");
    let wrap = KeyWrap::to(&session.public().expect("public"), &[3u8; 32]).expect("wrap");
    let bytes = Fixture::grant(Some(wrap)).signed(&home).expect("sign");
    let grant = Grant::verify(&bytes, &home.public(), 2, 1_010).expect("verify");
    assert_eq!(grant.level(), SessionLevel::SecondStep);
    assert_eq!(
        grant.key_wrap().as_ref().expect("wrap").open(&session),
        Ok([3u8; 32])
    );
    assert_eq!(
        Grant::verify(&bytes, &home.public(), 3, 1_010),
        Err(Error::WrongId)
    );
}

#[test]
fn a_grant_lives_one_minute() {
    let home = Signer::generate().expect("key");
    let bytes = Fixture::grant(None).signed(&home).expect("sign");
    assert_eq!(
        Grant::verify(&bytes, &home.public(), 2, 999),
        Err(Error::Expired)
    );
    assert_eq!(
        Grant::verify(&bytes, &home.public(), 2, 1_060),
        Err(Error::Expired)
    );
    let mut long = Fixture::grant(None);
    long.set_expires(2_000);
    let bytes = long.signed(&home).expect("sign");
    assert_eq!(
        Grant::verify(&bytes, &home.public(), 2, 1_010),
        Err(Error::Expired)
    );
}

#[test]
fn a_grant_from_another_box_is_refused() {
    let home = Signer::generate().expect("key");
    let stranger = Signer::generate().expect("key");
    let bytes = Fixture::grant(None).signed(&stranger).expect("sign");
    assert_eq!(
        Grant::verify(&bytes, &home.public(), 2, 1_010),
        Err(Error::WrongId)
    );
}
