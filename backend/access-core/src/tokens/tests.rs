use alloc::{format, string::String};

use super::text::Part;
use super::*;
use crate::envelope::Refusal;

fn asked(name: &str, scope: Scope, expires_in_days: Option<u32>) -> NewToken<'_> {
    NewToken::build()
        .name(name)
        .fingerprint("ab12")
        .scope(scope)
        .expires_in_days(expires_in_days)
        .owner(None)
        .done()
}

/// A book with one token, `scope` and `days` given, made at 1000.
fn book(scope: Scope, days: Option<u32>) -> (TokenBook, String, TokenView) {
    let mut book = TokenBook::default();
    let wanted = asked(" laptop ", scope, days).check(Some("AB12")).unwrap();
    let (token, view) = book.mint(&wanted, 1000, &mut rand::rng()).unwrap();
    (book, token, view)
}

/// `book`'s word on `token` for one call.
fn ask(
    book: &mut TokenBook,
    token: &str,
    signer: &str,
    method: &str,
    now: i64,
) -> Result<Admitted, Refusal> {
    let presented = Presented::read(token).ok_or(Refusal::Token)?;
    book.authenticate(&presented, signer, method, now)
}

#[test]
fn a_token_authenticates_only_with_its_own_key() {
    let (mut book, token, view) = book(Scope::Full, Some(30));
    assert!(token.starts_with("losos_pat_"));
    let length = Presented::prefix().len() + Part::Id.hex_len() + 1 + Part::Secret.hex_len();
    assert_eq!((token.len(), length), (59, 59));
    assert_eq!(*view.name(), "laptop");
    assert_eq!(*view.fingerprint(), "AB12");
    assert_eq!(view.expires(), Some(1000 + 30 * 86_400));
    assert!(ask(&mut book, &token, "ab12", "POST", 2000).is_ok());
    assert_eq!(
        ask(&mut book, &token, "00", "GET", 2000).unwrap_err(),
        Refusal::Token
    );
    // Last used was recorded; the token itself is nowhere in the book.
    assert_eq!(book.views()[0].last_used(), Some(2000));
    assert!(!serde_json::to_string(book.records())
        .unwrap()
        .contains(&token));
}

#[test]
fn a_wrong_secret_an_expired_or_revoked_token_is_refused() {
    let (mut book, token, view) = book(Scope::Read, Some(1));
    let mut wrong = token.clone();
    wrong.pop();
    wrong.push(if token.ends_with('0') { '1' } else { '0' });
    let mut refused = |token: &str, method, now| {
        ask(&mut book, token, "AB12", method, now)
            .map(|_| ())
            .unwrap_err()
    };
    assert_eq!(refused(&wrong, "GET", 1000), Refusal::Token);
    assert_eq!(refused("losos_pat_short_1", "GET", 1000), Refusal::Token);
    assert_eq!(refused(&token, "GET", 1000 + 86_400), Refusal::Token);
    assert_eq!(refused(&token, "POST", 1000), Refusal::Scope);
    book.revoke(view.id()).unwrap();
    assert_eq!(
        ask(&mut book, &token, "AB12", "GET", 1000).unwrap_err(),
        Refusal::Token
    );
    assert_eq!(book.revoke(view.id()), Err(TokenRefusal::NotFound));
}

#[test]
fn last_used_moves_at_most_once_a_minute() {
    let (mut book, token, _) = book(Scope::Read, None);
    let mut touched = |now| {
        ask(&mut book, &token, "AB12", "get", now)
            .unwrap()
            .touched()
    };
    assert!(touched(2000));
    assert!(!touched(2059));
    assert!(touched(2060));
}

#[test]
fn creation_checks_its_input() {
    let sentence = |wanted: NewToken<'_>, seeded| match wanted.check(seeded) {
        Err(TokenRefusal::Invalid(text)) => text,
        other => panic!("{other:?}"),
    };
    let read = |name, days| asked(name, Scope::Read, days);
    let long = "x".repeat(65);
    for name in ["  ", long.as_str()] {
        assert_eq!(
            sentence(read(name, None), Some("AB12")),
            "a token's name is 1 to 64 characters"
        );
    }
    assert_eq!(
        sentence(read("a\u{7}b", None), Some("AB12")),
        "a token's name cannot hold control characters"
    );
    assert_eq!(
        sentence(read("x", Some(0)), None),
        "that GPG key was not seeded here"
    );
    for days in [0, 3661] {
        assert_eq!(
            sentence(read("x", Some(days)), Some("AB12")),
            "a token expires after 1 to 3660 days, or never"
        );
    }
}

#[test]
fn a_full_book_takes_no_more() {
    let mut book = TokenBook::default();
    let mut add = |index: usize| {
        let name = format!("t{index}");
        let wanted = asked(&name, Scope::Read, None).check(Some("AB12")).unwrap();
        book.mint(&wanted, 0, &mut rand::rng()).map(|_| ())
    };
    for index in 0..Limit::Tokens.count() {
        add(index).unwrap();
    }
    let refused = add(32).unwrap_err();
    assert_eq!(refused, TokenRefusal::Full);
    assert_eq!(
        format!("{refused}"),
        "there are already 32 tokens; revoke one first"
    );
}

#[test]
fn a_backups_token_reaches_one_post() {
    assert!(BackupsRoute::allows("post", "/api/devices/backups"));
    assert!(!BackupsRoute::allows("GET", "/api/devices/backups"));
    assert!(!BackupsRoute::allows("POST", "/api/devices"));
}
