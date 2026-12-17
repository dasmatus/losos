//! A box with no seeded key makes no token.

use super::*;

#[test]
fn a_box_with_no_seeded_key_makes_no_token() {
    let daemon = Daemon::start("");
    let view: serde_json::Value =
        serde_json::from_str(&daemon.admin("GET", "/api/access", "").body).unwrap();
    assert_eq!(view["keys"].as_array().unwrap().len(), 0);
    let made = daemon.admin(
        "POST",
        "/api/access/tokens",
        r#"{"name": "x", "fingerprint": "00", "scope": "read", "expiresInDays": null}"#,
    );
    assert_eq!(made.status, 400);
}
