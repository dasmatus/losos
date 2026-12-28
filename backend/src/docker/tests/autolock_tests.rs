//! Docker's autolock calls.

use super::fake;
use crate::docker::Unlocking;
use serde_json::Value;

#[test]
fn autolock_keeps_the_rest_of_the_spec() {
    let swarm = r#"{"Version":{"Index":7},"Spec":{"Name":"default",
        "Raft":{"SnapshotInterval":10000},"EncryptionConfig":{"AutoLockManagers":false}}}"#;
    let (_dir, daemon, calls) = fake(vec![(200, swarm), (200, "")]);
    assert!(daemon.set_autolock(true).unwrap());
    assert_eq!(calls.recv().unwrap().0, "GET /swarm HTTP/1.0");
    let (line, body) = calls.recv().unwrap();
    assert_eq!(line, "POST /swarm/update?version=7 HTTP/1.0");
    let sent: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(sent["EncryptionConfig"]["AutoLockManagers"], true);
    assert_eq!(sent["Raft"]["SnapshotInterval"], 10000);
    assert_eq!(sent["Name"], "default");
}

#[test]
fn a_swarm_that_locks_is_left_alone() {
    let swarm = r#"{"Version":{"Index":7},"Spec":{"EncryptionConfig":{"AutoLockManagers":true}}}"#;
    let (_dir, daemon, _calls) = fake(vec![(200, swarm)]);
    assert!(!daemon.set_autolock(true).unwrap());
}

#[test]
fn a_wrong_key_is_told_from_a_refusal() {
    let (_dir, daemon, _calls) = fake(vec![
        (200, ""),
        (
            401,
            r#"{"message":"swarm could not be unlocked: invalid key provided"}"#,
        ),
        (400, r#"{"message":"invalid key string"}"#),
        (
            500,
            r#"{"message":"swarm component could not be started: manager stopped"}"#,
        ),
        (409, r#"{"message":"swarm is not locked"}"#),
    ]);
    assert_eq!(daemon.unlock("SWMKEY-1-a").unwrap(), Unlocking::Opened);
    assert_eq!(daemon.unlock("SWMKEY-1-b").unwrap(), Unlocking::WrongKey);
    assert_eq!(daemon.unlock("not a key").unwrap(), Unlocking::WrongKey);
    assert_eq!(daemon.unlock("SWMKEY-1-c").unwrap(), Unlocking::Stopped);
    let refused = daemon.unlock("SWMKEY-1-c").unwrap_err().to_string();
    assert!(refused.contains("not locked"), "{refused}");
    assert!(!refused.contains("SWMKEY"), "{refused}");
}
