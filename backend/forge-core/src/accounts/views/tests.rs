use super::*;
use crate::accounts::sample::Sample;
use alloc::vec::Vec;

#[test]
fn an_address_is_shown_to_its_owner_and_the_administrator() {
    let mut eva = Sample::user(2, "eva");
    eva.set_email("eva@example.org".into());
    let seen_by = |viewer: &Caller| AccountViews::user(&eva, viewer)["email"].clone();
    assert_eq!(seen_by(&Caller::nobody()), "");
    assert_eq!(seen_by(&Caller::person(Sample::user(3, "adam"))), "");
    assert_eq!(seen_by(&Caller::person(eva.clone())), "eva@example.org");
    assert_eq!(seen_by(&Caller::admin()), "eva@example.org");
    let shared = AccountViews::collaborator(&eva, Permission::Write, &Caller::nobody());
    assert_eq!(shared["permission"], "write");
    assert_eq!(shared["login"], "eva");
}

#[test]
fn a_token_shows_its_value_only_when_made() {
    let token = Token::build()
        .id(1)
        .user_id(2)
        .name("laptop".into())
        .last_eight("89abcdef".into())
        .scopes(Vec::new())
        .created("2026-01-01T00:00:00Z".into())
        .last_used(None)
        .done();
    assert!(AccountViews::token(&token).get("token").is_none());
    assert!(AccountViews::token(&token).get("user_id").is_none());
    assert_eq!(AccountViews::minted(&token, "secret")["token"], "secret");
}
