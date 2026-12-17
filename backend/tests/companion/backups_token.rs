//! A backups token fetches credentials and reads nothing.

use super::*;

#[test]
fn a_backups_token_fetches_credentials_and_reads_nothing() {
    let (addr, _) = login();
    let d = Daemon::start(&addr, true);
    let path = "/api/devices/backups";

    // Its one route: past the gate, to the handler, which checks the body.
    let (status, answer) = d.send("POST", path, Some(BACKUPS), "{}");
    assert_eq!(status, 400, "{answer}");
    let (status, answer) = d.send("POST", path, Some(BACKUPS), r#"{"device":"../x"}"#);
    assert_eq!(status, 400, "{answer}");
    // A good one reaches the apps, which this box does not run.
    let (status, answer) = d.send("POST", path, Some(BACKUPS), r#"{"device":"laptop"}"#);
    assert_ne!(status, 400, "{answer}");
    assert_ne!(status, 401, "{answer}");
    assert_ne!(status, 403, "{answer}");

    // Nothing else, not even what the companion reads.
    for (method, path) in [
        ("GET", "/api/me"),
        ("GET", "/api/status"),
        ("GET", "/api/devices/backups"),
        ("POST", "/api/devices/cloud"),
        ("POST", "/api/devices/repos"),
        ("POST", "/api/set-password"),
    ] {
        let (status, answer) = d.call(method, path, Some(BACKUPS));
        assert!(
            status == 403 || status == 404 || status == 405,
            "{method} {path}: {status} {answer}"
        );
    }
    let (_, answer) = d.call("GET", "/api/me", Some(BACKUPS));
    assert!(
        answer["error"].as_str().unwrap().contains("backups"),
        "{answer}"
    );

    // And the companion's token is not the backups'.
    assert_eq!(
        d.send("POST", path, Some(ADA), r#"{"device":"laptop"}"#).0,
        403
    );
}
