use super::{FirstTime, SetupCode};
use crate::admins::Admins;
use crate::counted::Counted;
use crate::refusal::Refusal;

fn waiting() -> FirstTime {
    let mut first = FirstTime::default();
    first.open(SetupCode::parse("ABCD-2345").unwrap());
    first
}

#[test]
fn a_code_is_read_back_however_it_is_typed() {
    let code = SetupCode::fresh(&Counted::default()).unwrap();
    assert_eq!(code.shown(), "2345-6789");
    for typed in ["2345-6789", "23456789", " 2345 6789 "] {
        assert!(SetupCode::parse(typed) == Some(code.clone()), "{typed}");
    }
    assert!(SetupCode::parse("abcd-wxyz") == SetupCode::parse("ABCDWXYZ"));
    for wrong in ["", "2345-678", "2345-67890", "ABCD-EFG0", "ABCD-EFGÄ"] {
        assert!(SetupCode::parse(wrong).is_none(), "{wrong}");
    }
}

#[test]
fn only_the_code_on_the_screen_opens_the_setup() {
    let mut first = waiting();
    assert!(first.waits());
    assert_eq!(first.check("abcd2345", 0), Ok(()));
    assert_eq!(first.check("ABCD-2346", 0), Err(Refusal::WrongCode));
    assert_eq!(first.check("", 0), Err(Refusal::WrongCode));
}

#[test]
fn a_gateway_with_an_admin_takes_no_code() {
    let mut first = waiting();
    first.close();
    assert!(!first.waits());
    assert_eq!(first.check("ABCD-2345", 0), Err(Refusal::SetUp));
}

#[test]
fn guessing_stops_after_thirty_tries_and_goes_on_later() {
    let mut first = waiting();
    for _ in 0..30 {
        assert_eq!(first.check("ABCD-2346", 10), Err(Refusal::WrongCode));
    }
    assert_eq!(first.check("ABCD-2345", 11), Err(Refusal::Banned));
    assert_eq!(first.check("ABCD-2345", 10 + 301), Ok(()));
}

#[test]
fn only_the_first_admin_is_made_by_the_setup() {
    let mut admins = Admins::default();
    assert_eq!(admins.found("eva", "hash".into(), 5), Ok(()));
    let late = admins.found("adam", "hash".into(), 6);
    assert_eq!(late, Err(Refusal::SetUp));
    assert!(admins.has("eva") && !admins.has("adam"));
}
