//! Docker's autolock calls, and what a box with a lost key does.

use super::fake;
use crate::docker::{LockState, Offer, Step, Unlocking};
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

#[test]
fn a_box_with_a_lost_key_joins_again_only_where_a_swarm_is_offered() {
    let offered = Offer {
        cluster: Some("c1".into()),
        managers: vec!["192.168.1.2:2377".into()],
        worker_token: Some("SWMTKN-w".into()),
        manager_token: Some("SWMTKN-m".into()),
        manager_count: 2,
        ..Offer::default()
    };
    let mine = Offer::default();
    let heard = vec![("beta".to_owned(), offered)];
    let step = |lock, heard: &[(String, Offer)]| Offer::rescue("alpha", &mine, lock, heard);
    assert_eq!(
        step(LockState::Lost, &heard),
        Step::Move {
            managers: vec!["192.168.1.2:2377".into()],
            token: "SWMTKN-m".into(),
            as_manager: true,
        }
    );
    assert_eq!(step(LockState::Opened, &heard), Step::Stay);
    assert_eq!(step(LockState::Stopped, &heard), Step::Stay);
    assert_eq!(step(LockState::Waiting, &heard), Step::Stay);
    // Alone, or beside a box with no Swarm: the owner decides.
    assert_eq!(step(LockState::Lost, &[]), Step::Stay);
    let idle = vec![("beta".to_owned(), Offer::default())];
    assert_eq!(step(LockState::Lost, &idle), Step::Stay);
}
