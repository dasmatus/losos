//! Guesses are slowed down.

use super::Daemon;

#[test]
fn wrong_owner_passwords_are_throttled_though_the_token_is_right() {
    let daemon = Daemon::start(None);
    let right = format!("Bearer {}", daemon.token());
    // A box with nobody in LosOS Login has no password to be wrong about, so
    // the spare key makes the owner first.
    let owner = r#"{"name":"owner","password":"Zqx-marmalade-77-parapet"}"#;
    let r = daemon.request("POST", "/api/setup/claim", Some(&right), Some(owner));
    assert_eq!(r.status, 200, "{}", r.body);
    let body = r#"{"password":"Not-the-owners-password-1","device":"laptop"}"#;

    // Each request signs in with the right token, which clears the token
    // throttle; the wrong passwords are counted apart and add up all the same.
    for _ in 0..11 {
        let r = daemon.request("POST", "/api/devices/cloud", Some(&right), Some(body));
        assert_eq!(r.status, 403, "{}", r.body);
        assert!(r.body.contains("wrongPassword"), "{}", r.body);
    }
    let r = daemon.request("POST", "/api/devices/cloud", Some(&right), Some(body));
    assert_eq!(r.status, 429, "{}", r.body);
    // Only guessing is held back: the rest of the API still answers.
    assert_eq!(
        daemon
            .request("GET", "/api/state", Some(&right), None)
            .status,
        200
    );
}
