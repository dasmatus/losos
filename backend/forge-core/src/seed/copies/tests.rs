use super::{Copies, Place};

#[test]
fn one_clone_is_made_and_goes_to_its_owner() {
    let at = |waiting, owned| Copies { waiting, owned };
    assert_eq!(at(false, None).missing(), Some(Place::Waiting));
    assert_eq!(at(false, Some(false)).missing(), Some(Place::Owner));
    assert_eq!(at(false, Some(true)).missing(), None);
    assert_eq!(at(true, None).missing(), None);
    assert_eq!(at(true, Some(false)).missing(), None);
    assert!(at(true, Some(false)).moves_in());
    assert!(!at(true, Some(true)).moves_in());
    assert!(!at(true, None).moves_in());
    assert!(!at(false, Some(false)).moves_in());
}
