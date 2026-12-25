use super::Cookie;
use crate::token::Token;
use alloc::borrow::ToOwned;
use alloc::format;

#[test]
fn reads_the_session_among_other_cookies() {
    let token = "b".repeat(43);
    let header = format!("theme=dark; losos_session={token}; other=1");
    assert_eq!(
        Cookie::Session
            .read(&header)
            .map(|read| read.expose().to_owned()),
        Some(token)
    );
}

#[test]
fn ignores_a_malformed_session_and_a_lookalike_name() {
    assert!(Cookie::Session.read("losos_session=short").is_none());
    let token = "c".repeat(43);
    assert!(Cookie::Session
        .read(&format!("xlosos_session={token}"))
        .is_none());
}

#[test]
fn sets_a_host_only_secure_cookie() {
    let token = Token::parse(&"d".repeat(43)).expect("shape");
    let set = Cookie::Session.set(&token, None);
    assert!(set.contains("Secure; HttpOnly; SameSite=Lax"));
    assert!(!set.contains("Domain"));
    assert!(!set.contains("Max-Age"));
    assert!(Cookie::Session
        .set(&token, Some(60))
        .ends_with("Max-Age=60"));
    assert!(Cookie::Session.clear().ends_with("Max-Age=0"));
}
