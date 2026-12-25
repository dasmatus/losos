//! Who the sign-in rules hold to their own account, and the marks for it.

use alloc::vec;
use alloc::vec::Vec;

use crate::standing::{Factors, PasswordLimit, Reason, Rules};

struct Case;

impl Case {
    fn days(count: u64) -> u64 {
        count * u64::from(PasswordLimit::DaySeconds.value())
    }

    fn rules(two_factor: bool, password_days: u32) -> Rules {
        Rules {
            two_factor,
            password_days,
        }
    }

    fn app() -> Factors {
        Factors {
            app: true,
            ..Factors::default()
        }
    }
}

#[test]
fn the_rules_hold_people_to_their_account() {
    let none = Factors::default();
    let key = Factors {
        passkeys: vec!["laptop".into()],
        ..Factors::default()
    };
    let off = Rules::default();
    assert_eq!(off.reasons(&none, 0, Case::days(10)), [] as [Reason; 0]);
    let two = Case::rules(true, 0);
    assert_eq!(two.reasons(&none, 0, 0), [Reason::TwoFactor]);
    assert_eq!(two.reasons(&Case::app(), 0, 0), [] as [Reason; 0]);
    assert_eq!(two.reasons(&key, 0, 0), [] as [Reason; 0]);
    let days = Case::rules(false, 30);
    assert_eq!(days.reasons(&none, 0, Case::days(30) - 1).len(), 0);
    assert_eq!(days.reasons(&none, 0, Case::days(30)), [Reason::Password]);
    assert_eq!(
        Case::rules(true, 30).reasons(&none, 0, Case::days(31)),
        [Reason::TwoFactor, Reason::Password]
    );
}

#[test]
fn a_password_runs_out_only_under_the_rule() {
    assert_eq!(Case::rules(true, 0).expires_at(500), None);
    assert_eq!(
        Case::rules(false, 2).expires_at(500),
        Some(500 + Case::days(2))
    );
}

#[test]
fn a_password_cannot_be_kept_past_the_longest() {
    let longest = PasswordLimit::LongestDays.value();
    assert!(Case::rules(false, longest).check().is_ok());
    assert!(Case::rules(false, longest + 1).check().is_err());
}

#[test]
fn marks_name_the_factor_and_the_hold() {
    let none = Factors::default();
    let both = Case::rules(true, 30);
    assert_eq!(both.marks(&Case::app(), 0, 0), ["losos-two-factor"]);
    assert_eq!(both.marks(&none, 0, 0), ["losos-locked"]);
    assert_eq!(
        both.marks(&Case::app(), 0, Case::days(30)),
        ["losos-two-factor", "losos-locked"]
    );
    assert_eq!(Rules::default().marks(&none, 0, 0), Vec::<&str>::new());
}
