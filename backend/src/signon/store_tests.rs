//! The session store: limits, ending one session, ending a person's.

use super::lifetime::Lifetime;
use super::rules::Level;
use super::store::Store;
use super::token::Token;

#[test]
fn a_session_is_found_by_its_token_only() {
    let store = Store::memory().expect("store");
    let token = store
        .begin("eva", Level::OneFactor, false, 1_000)
        .expect("begin");
    let found = store.find(&token, 1_001).expect("find").expect("live");
    assert_eq!(
        (found.name().as_str(), found.level()),
        ("eva", Level::OneFactor)
    );
    let stranger = Token::fresh(&crate::ring_crypto::RingCrypto).expect("random");
    assert!(store.find(&stranger, 1_001).expect("find").is_none());
}

#[test]
fn an_idle_session_ends_and_use_keeps_it_alive() {
    let store = Store::memory().expect("store");
    let token = store
        .begin("eva", Level::OneFactor, false, 0)
        .expect("begin");
    let idle = Lifetime::idle(false);
    assert!(store.find(&token, idle - 1).expect("find").is_some());
    assert!(store.find(&token, 2 * idle - 2).expect("find").is_some());
    assert!(store.find(&token, 3 * idle).expect("find").is_none());
    assert!(
        store.find(&token, 0).expect("find").is_none(),
        "deleted, not just hidden"
    );
}

#[test]
fn a_used_session_still_ends_at_its_absolute_limit() {
    let store = Store::memory().expect("store");
    let token = store
        .begin("eva", Level::OneFactor, false, 0)
        .expect("begin");
    let step = Lifetime::idle(false) / 2;
    let mut now = 0;
    while now + step < Lifetime::absolute(false) {
        now += step;
        assert!(store.find(&token, now).expect("find").is_some());
    }
    assert!(store
        .find(&token, Lifetime::absolute(false))
        .expect("find")
        .is_none());
}

#[test]
fn remembering_lasts_a_month() {
    let store = Store::memory().expect("store");
    let token = store
        .begin("eva", Level::OneFactor, true, 0)
        .expect("begin");
    assert!(store
        .find(&token, Lifetime::absolute(false) + 1)
        .expect("find")
        .is_some());
    assert!(store
        .find(&token, Lifetime::absolute(true))
        .expect("find")
        .is_none());
}

#[test]
fn ending_one_and_ending_a_person() {
    let store = Store::memory().expect("store");
    let one = store
        .begin("eva", Level::OneFactor, false, 0)
        .expect("begin");
    let two = store
        .begin("eva", Level::TwoFactor, false, 0)
        .expect("begin");
    let other = store
        .begin("oma", Level::OneFactor, false, 0)
        .expect("begin");
    store.end(&one).expect("end");
    assert!(store.find(&one, 1).expect("find").is_none());
    assert!(store.find(&two, 1).expect("find").is_some());
    assert_eq!(store.end_person("eva").expect("end person"), 1);
    assert!(store.find(&other, 1).expect("find").is_some());
}

#[test]
fn sweeping_deletes_only_expired_sessions() {
    let store = Store::memory().expect("store");
    let _old = store
        .begin("eva", Level::OneFactor, false, 0)
        .expect("begin");
    let kept = store
        .begin("eva", Level::OneFactor, true, 0)
        .expect("begin");
    assert_eq!(store.sweep(Lifetime::absolute(false)).expect("sweep"), 1);
    assert!(store
        .find(&kept, Lifetime::absolute(false))
        .expect("find")
        .is_some());
}
