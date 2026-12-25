use core::time::Duration;
use std::io::Read as _;
use std::string::String;

use crate::receipt::{Grace, Receipts};

/// Random bytes: every salt and password here is drawn at run time rather
/// than written out, because the tests are about equality and the clock.
fn random<const N: usize>() -> [u8; N] {
    let mut bytes = [0; N];
    std::fs::File::open("/dev/urandom")
        .and_then(|mut source| source.read_exact(&mut bytes))
        .expect("/dev/urandom");
    bytes
}

fn password() -> String {
    String::from_utf8_lossy(&random::<32>()).into_owned()
}

#[test]
fn the_same_password_inside_the_window_gets_the_account_back() {
    let start = Duration::from_secs(7);
    let pw = password();
    let mut receipts = Receipts::default();
    assert_eq!(
        receipts.replay(&password(), start),
        None,
        "nothing to replay before a claim"
    );
    receipts.remember("notshared", &pw, random(), start);
    assert_eq!(
        receipts.replay(&pw, start + Duration::from_secs(90)),
        Some("notshared")
    );
    receipts.forget();
    assert_eq!(receipts.replay(&pw, start), None);
}

#[test]
fn another_password_or_a_late_one_is_refused() {
    let start = Duration::from_secs(7);
    let end = start + Grace::window();
    let pw = password();
    let mut receipts = Receipts::default();
    receipts.remember("notshared", &pw, random(), start);
    assert_eq!(receipts.replay(&password(), start), None);
    assert_eq!(receipts.replay(&pw[..0], start), None);
    assert_eq!(receipts.replay(&pw, end), Some("notshared"));
    assert_eq!(receipts.replay(&pw, end + Duration::from_secs(1)), None);
    assert_eq!(receipts.replay(&pw, Duration::ZERO), Some("notshared"));
}

#[test]
fn the_salt_is_in_the_digest() {
    let pw = password();
    let salt = random();
    assert_ne!(
        Receipts::digest(&salt, &pw),
        Receipts::digest(&random(), &pw)
    );
    assert_eq!(Receipts::digest(&salt, &pw), Receipts::digest(&salt, &pw));
}
