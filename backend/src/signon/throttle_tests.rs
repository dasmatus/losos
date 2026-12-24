//! What counts against whom, and how much is kept.

use super::throttle::{Key, Regulation, Throttle};

#[test]
fn three_wrong_tries_ban_for_five_minutes() {
    let t = Throttle::default();
    let keys = [Key::Address("192.0.2.1")];
    assert!(!t.fail(&keys, 100));
    assert!(!t.fail(&keys, 110));
    assert!(t.fail(&keys, 120));
    assert!(t.banned(&keys, 419));
    assert!(!t.banned(&keys, 420));
}

#[test]
fn tries_older_than_two_minutes_do_not_count() {
    let t = Throttle::default();
    let keys = [Key::Address("192.0.2.1")];
    t.fail(&keys, 0);
    t.fail(&keys, 60);
    assert!(!t.fail(&keys, 200));
}

#[test]
fn success_clears_one_key_and_no_other() {
    let t = Throttle::default();
    let keys = [Key::Inside("eva"), Key::Address("192.0.2.1")];
    t.fail(&keys, 0);
    t.fail(&keys, 1);
    t.succeed(Key::Inside("eva"));
    assert!(!t.fail(&[Key::Inside("eva")], 2));
    assert!(t.fail(&[Key::Address("192.0.2.1")], 2));
}

#[test]
fn guessing_at_one_name_from_everywhere_is_still_banned() {
    let t = Throttle::default();
    for count in 1..Regulation::NameRetries.value() {
        assert!(!t.fail(&[Key::Name("eva")], count));
    }
    assert!(t.fail(&[Key::Name("eva")], 40));
    assert!(t.banned(&[Key::Name("eva")], 41));
}

#[test]
fn a_flood_of_made_up_names_lifts_no_ban() {
    let t = Throttle::default();
    for _ in 0..3 {
        t.fail(&[Key::Address("192.0.2.1")], 0);
    }
    for count in 0..Regulation::Entries.value() + 50 {
        t.fail(&[Key::Name(&count.to_string())], 1);
    }
    assert!(t.banned(&[Key::Address("192.0.2.1")], 2));
    assert_eq!(t.kept() as u64, Regulation::Entries.value());
}
