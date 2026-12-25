use crate::{Broken, DoorSide, Secret, WorkerSide};
use std::format;
use std::prelude::v1::*;

#[test]
fn both_sides_prove_the_same_secret() {
    let door = DoorSide::new(Secret::of_token("token").expect("a secret"), [1; 32]);
    // The machine reads the secret from a file.
    let hex = Secret::of_token("token").expect("a secret").hex();
    let read = Secret::read(&std::format!("{hex}\n")).expect("hex");
    let worker = WorkerSide::new(read, door.hello(), [2; 32]);
    let last = door.answer(&worker.reply()).expect("the worker's proof");
    assert_eq!(worker.check(&last), Ok(()));
}

#[test]
fn a_wrong_secret_is_refused_by_either_side() {
    let secret = |token| Secret::of_token(token).expect("a secret");
    let door = DoorSide::new(secret("token"), [1; 32]);
    let stranger = WorkerSide::new(secret("other"), door.hello(), [2; 32]);
    assert_eq!(door.answer(&stranger.reply()), Err(Broken::Unproven));

    let worker = WorkerSide::new(secret("token"), door.hello(), [2; 32]);
    let reply = worker.reply();
    // The worker's own proof sent back is not the door's.
    let echoed: [u8; 32] = reply[32..].try_into().expect("32 bytes");
    assert_eq!(worker.check(&echoed), Err(Broken::Unproven));
    assert_eq!(worker.check(&[0; 32]), Err(Broken::Unproven));
}

#[test]
fn a_recorded_proof_is_worth_nothing_with_another_nonce() {
    let secret = || Secret::of_token("token").expect("a secret");
    let first = DoorSide::new(secret(), [1; 32]);
    let worker = WorkerSide::new(secret(), first.hello(), [2; 32]);
    let last = first.answer(&worker.reply()).expect("proof");
    let again = WorkerSide::new(secret(), first.hello(), [3; 32]);
    assert_eq!(again.check(&last), Err(Broken::Unproven));
    let later = DoorSide::new(secret(), [9; 32]);
    assert_eq!(later.answer(&worker.reply()), Err(Broken::Unproven));
}

#[test]
fn the_secret_is_the_documented_hmac() {
    // printf losos-t3code-worker-v1 | openssl dgst -sha256 -hmac token
    let hex = Secret::of_token("token").expect("a secret").hex();
    assert_eq!(
        hex,
        "638becf47d80e6ab428dba1fd169f6f22b949d14ea859ccef727e404a48589fc"
    );
}

/// Worked out with Python's `hmac`.
#[test]
fn both_proofs_are_the_documented_hmac() {
    let secret = || Secret::of_token("0f1e2d3c4b5a69788796a5b4c3d2e1f0\n").expect("a secret");
    let door = DoorSide::new(secret(), [1; 32]);
    let reply = WorkerSide::new(secret(), [1; 32], [2; 32]).reply();
    let hex = |proof: &[u8]| {
        let digits: Vec<String> = proof.iter().map(|byte| format!("{byte:02x}")).collect();
        digits.concat()
    };
    assert_eq!(
        hex(&reply[32..]),
        "7dad7c13ce83056befce1498625b6178b044327da726119494f450e140f66054"
    );
    assert_eq!(
        hex(&door.answer(&reply).expect("proof")),
        "a74ef8593226659168860a83c28cedba7879f4ceda27e26f08a84db404a810a4"
    );
}

#[test]
fn a_secret_does_not_show_itself_in_a_log() {
    let secret = Secret::of_token("a token").expect("a secret");
    assert_eq!(format!("{secret:?}"), "Secret");
}

#[test]
fn no_secret_is_made_of_nothing() {
    assert!(Secret::of_token(" \n").is_err());
    assert!(Secret::read("").is_err());
    assert!(Secret::read(&"zz".repeat(32)).is_err());
}

#[test]
fn a_tokens_line_end_does_not_matter() {
    let clean = Secret::of_token("token").unwrap().hex();
    assert_eq!(Secret::of_token("token\n").unwrap().hex(), clean);
}
