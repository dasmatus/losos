use super::*;
use crate::keys::HostKey;

fn asked<'a>(
    name: &'a str,
    fingerprint: &'a str,
    scope: Scope,
    expires_in_days: Option<u32>,
) -> NewToken<'a> {
    NewToken {
        name,
        fingerprint,
        scope,
        expires_in_days,
        owner: None,
    }
}

#[test]
fn a_companion_reads_its_routes_and_nothing_else() {
    assert!(companion_route("GET", "/api/me"));
    assert!(companion_route("get", "/api/cloud/text?q=salmon"));
    assert!(!companion_route("POST", "/api/me"));
    assert!(!companion_route("GET", "/api/settings"));
    assert!(!companion_route("GET", "/api/cloud/files/../settings"));
    assert!(!companion_route("GET", "/api/cloud/filesx"));
    assert!(!companion_route("GET", "/api/access/tokens"));
    assert!(companion_route("GET", "/api/mail/messages?mailbox=a&q=x"));
    assert!(companion_route("GET", "/api/mail/messages/Ma1b-2_c"));
    assert!(!companion_route("GET", "/api/mail/messages/m1/html"));
    assert!(!companion_route("GET", "/api/mail/messages/"));
    assert!(!companion_route("GET", "/api/mail/messages/m%2F1"));
    assert!(!companion_route("GET", "/api/mail/attachments/b1"));
    assert!(!companion_route("POST", "/api/mail/messages/m1"));
    assert!(!companion_route("GET", "/api/mail/send"));
}

fn ring() -> (Keyring, String) {
    let k = HostKey::generate("Owner").unwrap();
    (
        Keyring::parse(k.armored_public()).unwrap(),
        k.fingerprint().to_string(),
    )
}

fn store(tag: &str) -> Tokens {
    let dir = std::env::temp_dir().join(format!("losos-tokens-{}-{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    Tokens::new(dir.join("tokens.json"))
}

#[test]
fn a_token_authenticates_only_with_its_own_key() {
    let (ring, fp) = ring();
    let t = store("own");
    let (token, view) = t
        .create(&ring, &asked("laptop", &fp, Scope::Full, Some(30)), 1000)
        .unwrap();
    assert!(token.starts_with("losos_pat_"));
    assert_eq!(token.len(), PREFIX.len() + ID_HEX + 1 + SECRET_HEX);
    assert_eq!(view.expires, Some(1000 + 30 * 86_400));
    assert!(t.authenticate(&token, &fp, "POST", 2000).is_ok());
    assert_eq!(
        t.authenticate(&token, "00", "GET", 2000).unwrap_err(),
        Refusal::Token
    );
    // Last used was recorded; the hash never leaves the file.
    let listed = t.list().unwrap();
    assert_eq!(listed[0].last_used, Some(2000));
    let raw = std::fs::read_to_string(t.path()).unwrap();
    assert!(!raw.contains(&token));
}

#[test]
fn a_wrong_secret_an_expired_or_revoked_token_is_refused() {
    let (ring, fp) = ring();
    let t = store("dead");
    let (token, view) = t
        .create(&ring, &asked("laptop", &fp, Scope::Read, Some(1)), 1000)
        .unwrap();
    let mut wrong = token.clone();
    wrong.pop();
    wrong.push(if token.ends_with('0') { '1' } else { '0' });
    assert_eq!(
        t.authenticate(&wrong, &fp, "GET", 1000).unwrap_err(),
        Refusal::Token
    );
    assert_eq!(
        t.authenticate(&token, &fp, "GET", 1000 + 86_400)
            .unwrap_err(),
        Refusal::Token
    );
    assert_eq!(
        t.authenticate(&token, &fp, "POST", 1000).unwrap_err(),
        Refusal::Scope
    );
    t.revoke(&view.id).unwrap();
    assert_eq!(
        t.authenticate(&token, &fp, "GET", 1000).unwrap_err(),
        Refusal::Token
    );
    assert!(matches!(t.revoke(&view.id), Err(TokenError::NotFound)));
}

#[test]
fn creation_checks_its_input() {
    let (ring, fp) = ring();
    let t = store("input");
    assert!(matches!(
        t.create(&ring, &asked("  ", &fp, Scope::Read, None), 0),
        Err(TokenError::Invalid(_))
    ));
    assert!(matches!(
        t.create(&ring, &asked("x", "ABCD", Scope::Read, None), 0),
        Err(TokenError::Invalid(_))
    ));
    assert!(matches!(
        t.create(&ring, &asked("x", &fp, Scope::Read, Some(0)), 0),
        Err(TokenError::Invalid(_))
    ));
    for i in 0..MAX_TOKENS {
        t.create(&ring, &asked(&format!("t{i}"), &fp, Scope::Read, None), 0)
            .unwrap();
    }
    assert!(matches!(
        t.create(&ring, &asked("one more", &fp, Scope::Read, None), 0),
        Err(TokenError::Full)
    ));
}

#[test]
fn paths_stay_inside_the_api_and_away_from_tokens() {
    let allowed = ["/api/"];
    let forbidden = ["/api/access", "/api/setup", "/api/sign-in"];
    let ok = |p| path_allowed(p, &allowed, &forbidden);
    assert!(ok("/api/state"));
    assert!(ok("/api/apps?view=all"));
    assert!(!ok("/api/access/tokens"));
    assert!(!ok("/api/access"));
    assert!(!ok("/api/accessories/../access/tokens"));
    assert!(!ok("/api/setup/claim"));
    assert!(!ok("/api/sign-in"));
    assert!(!ok("/apifoo"));
    assert!(!ok("/handbook/"));
    assert!(!ok("/api//access"));
    assert!(!ok("/api/state #"));
    assert!(ok("/api/accessibility"));
}

#[test]
fn a_percent_escape_does_not_hide_a_forbidden_route() {
    let allowed = ["/api/"];
    let forbidden = ["/api/access", "/api/setup"];
    let ok = |p| path_allowed(p, &allowed, &forbidden);
    assert!(!ok("/api/%61ccess/tokens"));
    assert!(!ok("/api/%61%63%63%65%73%73"));
    assert!(!ok("/api/acc%65ss?x=1"));
    assert!(!ok("/api/%73etup/claim"));
    assert!(!ok("%2Fapi/access"));
    assert!(!ok("/api/%2e%2e/handbook"));
    assert!(!ok("/api/x%2F%2Faccess"));
    assert!(!ok("/api/%2561ccess/tokens"));
    assert!(!ok("/api/%zzccess"));
    assert!(!ok("/api/%6"));
    assert!(!ok("/api/%ff"));
    assert!(ok("/api/mail/messages/m%2D1"));
    assert!(ok("/api/cloud/files?path=%2FDocuments%2F%C3%81+b"));
}
