use super::*;

// Every salt and password here is drawn at run time rather than written
// out: the tests are about equality and the clock, not about any value.
fn salt() -> [u8; 16] {
    urandom().expect("/dev/urandom")
}

fn password() -> String {
    String::from_utf8_lossy(&urandom::<32>().expect("/dev/urandom")).into_owned()
}

#[test]
fn the_same_password_inside_the_window_gets_the_account_back() {
    let t0 = Instant::now();
    let pw = password();
    let mut r = Receipts::default();
    assert_eq!(
        r.replay_at(&password(), t0),
        None,
        "nothing to replay before a claim"
    );
    r.remember_at("notshared", &pw, salt(), t0);
    assert_eq!(
        r.replay_at(&pw, t0 + Duration::from_secs(90)),
        Some("notshared")
    );
}

#[test]
fn another_password_or_a_late_one_is_refused() {
    let t0 = Instant::now();
    let pw = password();
    let mut r = Receipts::default();
    r.remember_at("notshared", &pw, salt(), t0);
    assert_eq!(r.replay_at(&password(), t0), None);
    assert_eq!(r.replay_at(&pw[..0], t0), None);
    assert_eq!(r.replay_at(&pw, t0 + GRACE), Some("notshared"));
    assert_eq!(r.replay_at(&pw, t0 + GRACE + Duration::from_secs(1)), None);
}

#[test]
fn remember_salts_from_the_kernel_and_replays() {
    let pw = password();
    let mut r = Receipts::default();
    r.remember("notshared", &pw);
    assert_eq!(r.replay(&pw), Some("notshared"));
}

#[test]
fn the_salt_is_in_the_digest() {
    let pw = password();
    let s = salt();
    assert_ne!(digest(&s, &pw), digest(&salt(), &pw));
    assert_eq!(digest(&s, &pw), digest(&s, &pw));
}
