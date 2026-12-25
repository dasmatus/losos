use super::{Approval, Level};
use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec::Vec;

fn groups(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

#[test]
fn the_marks_decide() {
    let none = groups(&[]);
    assert_eq!(Approval::of(&none, Level::OneFactor), Approval::Allowed);
    let locked = groups(&["losos-locked", "losos-two-factor"]);
    assert_eq!(Approval::of(&locked, Level::TwoFactor), Approval::Locked);
    let two = groups(&["losos-two-factor"]);
    assert_eq!(Approval::of(&two, Level::OneFactor), Approval::SecondStep);
    assert_eq!(Approval::of(&two, Level::TwoFactor), Approval::Allowed);
}

#[test]
fn redirects_carry_the_way_back() {
    assert_eq!(
        Approval::second_step("/auth/device?user_code=BCDFGHJK"),
        "/auth/?rd=%2Fauth%2Fdevice%3Fuser_code%3DBCDFGHJK&step=second"
    );
    assert!(Approval::sign_in("/auth/device").starts_with("/auth/?rd=%2Fauth"));
}
