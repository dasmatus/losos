use alloc::vec;

use super::{HeadTaken, Standing};
use crate::role::Role;

fn standing(role: Option<Role>, home: Option<&str>) -> Standing {
    Standing {
        role,
        home: home.map(Into::into),
    }
}

#[test]
fn a_head_is_taken_from_the_first_box_and_then_only_from_it() {
    let nobody = Standing::default();
    assert_eq!(nobody.takes_head("a", true), HeadTaken::First);
    assert_eq!(nobody.takes_head("a", false), HeadTaken::No);
    let held = standing(Some(Role::Candidate), Some("a"));
    for standby in [true, false] {
        assert_eq!(held.takes_head("a", standby), HeadTaken::Known);
        assert_eq!(held.takes_head("evil", standby), HeadTaken::No);
    }
    for role in [Role::Home, Role::Shared] {
        let kept = standing(Some(role), Some("a"));
        assert_eq!(kept.takes_head("a", true), HeadTaken::No, "{role:?}");
    }
}

#[test]
fn a_candidate_without_a_home_takes_nothing() {
    let adrift = standing(Some(Role::Candidate), None);
    assert_eq!(adrift.takes_head("a", true), HeadTaken::No);
    assert!(!adrift.takes_objects("a"));
    assert!(!adrift.takes_objects(""));
}

#[test]
fn objects_come_from_home_or_into_a_shared_folder() {
    assert!(standing(Some(Role::Candidate), Some("a")).takes_objects("a"));
    assert!(!standing(Some(Role::Candidate), Some("a")).takes_objects("evil"));
    assert!(standing(Some(Role::Shared), None).takes_objects("anyone"));
    assert!(!standing(Some(Role::Home), None).takes_objects("a"));
    assert!(!Standing::default().takes_objects("a"));
}

#[test]
fn only_home_may_have_a_candidate_drop_a_person() {
    assert!(standing(Some(Role::Candidate), Some("a")).takes_drop("a"));
    assert!(!standing(Some(Role::Candidate), Some("a")).takes_drop("evil"));
    assert!(!standing(Some(Role::Candidate), None).takes_drop("a"));
    assert!(!standing(Some(Role::Home), Some("a")).takes_drop("a"));
    assert!(!standing(Some(Role::Shared), Some("a")).takes_drop("a"));
}

#[test]
fn a_persons_own_head_is_told_to_nobody() {
    assert_eq!(Standing::told_head(Some((Role::Shared, vec![1]))), [1]);
    for found in [
        None,
        Some((Role::Home, vec![1])),
        Some((Role::Candidate, vec![1])),
    ] {
        assert_eq!(Standing::told_head(found), [] as [u8; 0]);
    }
}
