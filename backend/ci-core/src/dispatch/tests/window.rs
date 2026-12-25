//! The hours a box lends its runner.

use crate::dispatch::{Lend, Window};

fn holds(start: &str, end: &str, hour: u32, minute: u32) -> bool {
    Window { start, end }.holds(hour * 60 + minute)
}

#[test]
fn a_window_over_midnight_holds_both_sides_of_it() {
    let night = |hour, minute| holds("23:00", "07:00", hour, minute);
    assert!(!night(22, 59));
    assert!(night(23, 0));
    assert!(night(23, 59));
    assert!(night(0, 0));
    assert!(night(6, 59));
    assert!(!night(7, 0));
    assert!(!night(12, 0));
}

#[test]
fn a_window_in_the_day_holds_only_its_hours() {
    assert!(!holds("09:00", "17:00", 8, 59));
    assert!(holds("09:00", "17:00", 9, 0));
    assert!(holds("09:00", "17:00", 16, 59));
    assert!(!holds("09:00", "17:00", 17, 0));
    assert!(!holds("09:00", "17:00", 0, 0));
}

#[test]
fn a_window_that_touches_midnight_or_is_empty() {
    // To midnight, and from it.
    assert!(holds("20:00", "00:00", 23, 59));
    assert!(!holds("20:00", "00:00", 0, 0));
    assert!(holds("00:00", "06:00", 0, 0));
    assert!(!holds("00:00", "06:00", 23, 59));
    // The same time twice is no time at all.
    for hour in [0, 8, 23] {
        assert!(!holds("08:00", "08:00", hour, 0));
    }
}

#[test]
fn a_window_that_cannot_be_read_holds_nothing() {
    for bad in ["", "7", "24:00", "12:60", "a:b", "-1:00"] {
        assert!(!holds(bad, "07:00", 1, 0), "{bad}");
        assert!(!holds("23:00", bad, 23, 30), "{bad}");
    }
    assert!(holds(" 23:00 ", "7:0", 6, 59));
}

#[test]
fn a_box_lends_as_it_was_told() {
    let night = Some(Window {
        start: "23:00",
        end: "07:00",
    });
    assert!(Lend::Always.at(None, 720));
    assert!(!Lend::Never.at(night, 30));
    assert!(Lend::Window.at(night, 30));
    assert!(!Lend::Window.at(night, 720));
    assert!(!Lend::Window.at(None, 30));
    for lend in [Lend::Always, Lend::Window, Lend::Never] {
        assert_eq!(Lend::parse(lend.as_str()), Some(lend));
        assert_eq!(Lend::saved(Some(lend.as_str())), lend);
    }
    assert_eq!(Lend::parse("sometimes"), None);
    assert_eq!(Lend::saved(Some("sometimes")), Lend::Window);
    assert_eq!(Lend::saved(None), Lend::Window);
}
