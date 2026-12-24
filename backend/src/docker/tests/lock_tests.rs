//! One pass of [`SwarmLock`] at a time, over a stand-in daemon and store.

use super::fake;
use crate::credentials::{Credentials, FakeSeal, Ring};
use crate::docker::{LockState, Retry, SwarmLock};
use serde_json::{json, Value};
use std::path::Path;

/// The canned answers of a daemon.
struct Said;

impl Said {
    fn manager() -> (u16, &'static str) {
        (
            200,
            r#"{"Swarm":{"LocalNodeState":"active","ControlAvailable":true,"Cluster":{"ID":"c1"}}}"#,
        )
    }

    fn locked() -> (u16, &'static str) {
        (200, r#"{"Swarm":{"LocalNodeState":"locked"}}"#)
    }

    fn swarm(on: bool) -> (u16, &'static str) {
        let body = if on {
            r#"{"Version":{"Index":1},"Spec":{"EncryptionConfig":{"AutoLockManagers":true}}}"#
        } else {
            r#"{"Version":{"Index":1},"Spec":{"EncryptionConfig":{"AutoLockManagers":false}}}"#
        };
        (200, body)
    }

    /// A count of restarts of its own, in a folder of `dir` that is not
    /// there yet: a fresh box has no `/run/losos`.
    fn tries(dir: &Path) -> Retry {
        Retry::at(dir.join("losos/retries"))
    }

    fn key() -> (u16, &'static str) {
        (200, r#"{"UnlockKey":"SWMKEY-1-one"}"#)
    }
}

/// A store in `dir` that declares the key, sealing into `into`.
fn store(dir: &Path, into: &Path) -> Credentials {
    let registry = dir.join("credentials.json");
    let text = json!({
        "store": into, "runtimeDir": dir, "key": "host",
        "entries": [{
            "name": SwarmLock::credential(), "app": "mesh", "description": "", "format": null,
            "services": [], "restart": [], "rotate": false, "pane": null,
        }],
    });
    std::fs::write(&registry, text.to_string()).unwrap();
    Credentials::new(registry, Box::new(FakeSeal::default()), Box::new(Ring))
}

#[test]
fn a_manager_is_locked_and_its_key_sealed_once() {
    let kept = tempfile::tempdir().unwrap();
    let again = [
        Said::manager(),
        Said::swarm(true),
        Said::swarm(true),
        Said::key(),
    ];
    let mut answers = vec![
        Said::manager(),
        Said::swarm(false),
        Said::swarm(false),
        (200, ""),
        Said::key(),
    ];
    answers.extend(again);
    answers.extend(again);
    let (_dir, daemon, _calls) = fake(answers);
    let mut lock = SwarmLock::new(
        daemon,
        store(kept.path(), kept.path()),
        Said::tries(kept.path()),
    );
    assert_eq!(lock.pass().unwrap(), LockState::Locked);
    let sealed = store(kept.path(), kept.path()).get(SwarmLock::credential());
    assert_eq!(sealed.unwrap().as_deref(), Some(&b"SWMKEY-1-one"[..]));
    // The second pass finds the same key and leaves the file as it is; one
    // that is gone is sealed again.
    let file = kept.path().join(SwarmLock::credential());
    std::fs::write(&file, "untouched").unwrap();
    assert_eq!(lock.pass().unwrap(), LockState::Locked);
    assert_eq!(std::fs::read(&file).unwrap(), b"untouched");
    std::fs::remove_file(&file).unwrap();
    assert_eq!(lock.pass().unwrap(), LockState::Locked);
    assert!(file.exists());
}

#[test]
fn autolock_goes_off_again_when_the_key_cannot_be_sealed() {
    let kept = tempfile::tempdir().unwrap();
    let (_dir, daemon, calls) = fake(vec![
        Said::manager(),
        Said::swarm(false),
        Said::swarm(false),
        (200, ""),
        Said::key(),
        Said::swarm(true),
        (200, ""),
    ]);
    let nowhere = kept.path().join("missing");
    let mut lock = SwarmLock::new(
        daemon,
        store(kept.path(), &nowhere),
        Said::tries(kept.path()),
    );
    lock.pass().unwrap_err();
    assert_eq!(lock.rest().as_secs(), 60);
    let (line, body) = calls.iter().take(7).last().unwrap();
    assert!(line.starts_with("POST /swarm/update"), "{line}");
    let sent: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(sent["EncryptionConfig"]["AutoLockManagers"], false);
}

#[test]
fn a_locked_daemon_gets_the_sealed_key() {
    let kept = tempfile::tempdir().unwrap();
    let sealing = store(kept.path(), kept.path());
    let put = sealing.put(SwarmLock::credential(), b"SWMKEY-1-one");
    assert!(put.unwrap().is_ok());
    let wrong = (401, r#"{"message":"invalid key provided"}"#);
    let (_dir, daemon, calls) = fake(vec![Said::locked(), (200, ""), Said::locked(), wrong]);
    let mut lock = SwarmLock::new(daemon, sealing, Said::tries(kept.path()));
    assert_eq!(lock.pass().unwrap(), LockState::Opened);
    assert_eq!(lock.rest().as_secs(), 5);
    let (line, body) = calls.iter().nth(1).unwrap();
    assert_eq!(line, "POST /swarm/unlock HTTP/1.0");
    assert_eq!(body, r#"{"UnlockKey":"SWMKEY-1-one"}"#);
    assert_eq!(lock.pass().unwrap(), LockState::Lost);
}

#[test]
fn a_locked_daemon_with_nothing_sealed_is_lost() {
    let kept = tempfile::tempdir().unwrap();
    let (_dir, daemon, _calls) = fake(vec![Said::locked()]);
    let mut lock = SwarmLock::new(
        daemon,
        store(kept.path(), kept.path()),
        Said::tries(kept.path()),
    );
    assert_eq!(lock.pass().unwrap(), LockState::Lost);
}

#[test]
fn a_box_the_others_do_not_reach_waits_longer_each_time() {
    let waits: Vec<u64> = (0..9).map(|n| Retry::wait(n).as_secs()).collect();
    assert_eq!(waits, [0, 0, 30, 60, 120, 240, 480, 600, 600]);
    let kept = tempfile::tempdir().unwrap();
    let sealing = store(kept.path(), kept.path());
    let put = sealing.put(SwarmLock::credential(), b"SWMKEY-1-one");
    assert!(put.unwrap().is_ok());
    let stopped = (
        500,
        r#"{"message":"swarm component could not be started: refused"}"#,
    );
    let (_dir, daemon, _calls) = fake(vec![
        Said::locked(),
        stopped,
        Said::locked(),
        stopped,
        Said::locked(),
        Said::locked(),
        (200, ""),
    ]);
    let mut lock = SwarmLock::new(daemon, sealing, Said::tries(kept.path()));
    let tries = Said::tries(kept.path());
    // The first restart is followed by a try at once, the second is not.
    assert_eq!(lock.pass().unwrap(), LockState::Stopped);
    tries.count().unwrap();
    assert_eq!(lock.pass().unwrap(), LockState::Stopped);
    tries.count().unwrap();
    assert_eq!(lock.pass().unwrap(), LockState::Waiting);
    // Half a minute later it tries again, and one that works ends the count.
    let file = std::fs::File::options()
        .write(true)
        .open(kept.path().join("losos/retries"));
    let before = std::time::SystemTime::now() - std::time::Duration::from_secs(31);
    file.unwrap().set_modified(before).unwrap();
    assert_eq!(lock.pass().unwrap(), LockState::Opened);
    assert!(!kept.path().join("losos/retries").exists());
}
