//! Pairing proofs: each side proves the code over its name, address and key.
use losos_hivemind::hybrid::Signer;
use losos_hivemind_server::pairing::{Claim, Code, Offer};

const A: Claim<'static> = Claim {
    name: "a.local",
    url: "ws://a.local:2334",
};
const B: Claim<'static> = Claim {
    name: "b.local",
    url: "ws://b.local:2334",
};

#[test]
fn both_boxes_learn_each_others_key() {
    let code = Code::from_random(&[7; 13]);
    assert_eq!(code.0.len(), 20);
    let (a, b) = (
        Signer::generate().expect("a"),
        Signer::generate().expect("b"),
    );
    let shown = code.shown_offer(A, a.public());
    let typed = Code(code.0.to_uppercase()).typed_offer(B, b.public());
    let shown = Offer::decode(&shown.encode()).expect("decode");
    assert_eq!(code.accept(B, &typed, false), Ok(b.public()));
    assert_eq!(code.accept(A, &shown, true), Ok(a.public()));
}

#[test]
fn a_box_without_the_code_is_refused() {
    let code = Code::from_random(&[7; 13]);
    let wrong = Code::from_random(&[8; 13]);
    let m = Signer::generate().expect("m");
    assert!(code
        .accept(B, &wrong.typed_offer(B, m.public()), false)
        .is_err());
}

#[test]
fn a_proof_for_one_side_does_not_pass_for_the_other() {
    let code = Code::from_random(&[7; 13]);
    let a = Signer::generate().expect("a");
    assert!(code
        .accept(A, &code.shown_offer(A, a.public()), false)
        .is_err());
}

#[test]
fn a_changed_name_or_address_is_refused() {
    let code = Code::from_random(&[7; 13]);
    let b = Signer::generate().expect("b");
    let typed = code.typed_offer(B, b.public());
    let moved = Claim {
        url: "ws://evil.local:2334",
        ..B
    };
    let renamed = Claim {
        name: "a.local",
        ..B
    };
    assert!(code.accept(moved, &typed, false).is_err());
    assert!(code.accept(renamed, &typed, false).is_err());
}
