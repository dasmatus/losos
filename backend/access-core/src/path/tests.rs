use super::*;

#[test]
fn paths_stay_inside_the_api_and_away_from_tokens() {
    let allowed = ["/api/"];
    let forbidden = ["/api/access", "/api/setup", "/api/sign-in"];
    let ok = |p| CallPath(p).allowed(&allowed, &forbidden);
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
    let ok = |p| CallPath(p).allowed(&allowed, &forbidden);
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
