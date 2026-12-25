use super::*;
use crate::accounts::sample::Sample;
use alloc::string::String;

#[test]
fn a_route_says_what_its_caller_lacks() {
    let nobody = Caller::nobody();
    let eva = Caller::person(Sample::user(2, "eva"));
    let said = |answer: Result<(), Refusal>| answer.unwrap_err();
    assert_eq!(nobody.need_person().unwrap_err().status(), 401);
    assert_eq!(Caller::admin().need_person().unwrap_err().status(), 401);
    assert_eq!(*eva.need_person().unwrap().login(), "eva");
    assert_eq!(said(eva.need_admin()).status(), 403);
    assert!(Caller::admin().need_admin().is_ok());
    assert_eq!(said(nobody.may_look(true)).status(), 401);
    assert!(nobody.may_look(false).is_ok());
    assert!(eva.may_look(true).is_ok());
    assert!(Caller::admin().may_look(true).is_ok());
}

#[test]
fn a_token_is_told_what_it_does_not_allow() {
    let mut eva = Caller::person(Sample::user(2, "eva"));
    assert!(eva.need_scope("issue", true).is_ok());
    assert!(eva.need_sign_in().is_ok());
    eva.set_scopes(Some([String::from("read:issue")].to_vec()));
    assert!(eva.need_scope("issue", false).is_ok());
    assert_eq!(
        *eva.need_scope("issue", true).unwrap_err().message(),
        "The token does not allow writing issue."
    );
    assert_eq!(
        *eva.need_scope("user", false).unwrap_err().message(),
        "The token does not allow reading user."
    );
    assert_eq!(eva.need_sign_in().unwrap_err().status(), 403);
}
