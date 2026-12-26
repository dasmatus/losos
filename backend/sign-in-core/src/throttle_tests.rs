//! What counts against whom, and how much is kept.

use super::throttle::{Key, Regulation, Throttle};
use alloc::string::ToString;

#[test]
fn three_wrong_tries_ban_for_five_minutes() {
    let mut counts = Throttle::default();
    let keys = [Key::Address("192.0.2.1")];
    assert!(!counts.fail(&keys, 100));
    assert!(!counts.fail(&keys, 110));
    assert!(counts.fail(&keys, 120));
    assert!(counts.banned(&keys, 419));
    assert!(!counts.banned(&keys, 420));
}

#[test]
fn tries_older_than_two_minutes_do_not_count() {
    let mut counts = Throttle::default();
    let keys = [Key::Address("192.0.2.1")];
    counts.fail(&keys, 0);
    counts.fail(&keys, 60);
    assert!(!counts.fail(&keys, 200));
}

#[test]
fn success_clears_one_key_and_no_other() {
    let mut counts = Throttle::default();
    let keys = [Key::Inside("eva"), Key::Address("192.0.2.1")];
    counts.fail(&keys, 0);
    counts.fail(&keys, 1);
    counts.succeed(Key::Inside("eva"));
    assert!(!counts.fail(&[Key::Inside("eva")], 2));
    assert!(counts.fail(&[Key::Address("192.0.2.1")], 2));
}

#[test]
fn guessing_at_one_name_from_everywhere_is_still_banned() {
    let mut counts = Throttle::default();
    for count in 1..Regulation::NameRetries.value() {
        assert!(!counts.fail(&[Key::Name("eva")], count));
    }
    assert!(counts.fail(&[Key::Name("eva")], 40));
    assert!(counts.banned(&[Key::Name("eva")], 41));
}

#[test]
fn a_flood_of_made_up_names_lifts_no_ban() {
    let mut counts = Throttle::default();
    for _ in 0..3 {
        counts.fail(&[Key::Address("192.0.2.1")], 0);
    }
    for count in 0..Regulation::Entries.value() + 50 {
        counts.fail(&[Key::Name(&count.to_string())], 1);
    }
    assert!(counts.banned(&[Key::Address("192.0.2.1")], 2));
    assert_eq!(counts.kept() as u64, Regulation::Entries.value());
}
