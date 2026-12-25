//! Syncing turned off and on again while it runs.

use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::json;

use super::pair::Pair;
use crate::app::{Kept, Syncing};
use crate::keychain::own::PrivateFiles;

fn arrives(pair: &Pair, path: &str) -> bool {
    let until = Instant::now() + Duration::from_secs(8);
    while Instant::now() < until && pair.read(path).is_none() {
        std::thread::sleep(Duration::from_millis(50));
    }
    pair.read(path).is_some()
}

fn keep(syncing: &Syncing, pair: &Pair, secret: &str) {
    let mut credential = pair.cloud().credential();
    credential.set_secret(secret.into());
    let kept = json!(Kept::build()
        .credential(credential)
        .pin(None)
        .device("iPhone".into())
        .done());
    let named = [
        ("service", "losos"),
        ("kind", "app-sync"),
        ("url", &**syncing.url()),
    ];
    let keychain = syncing.keychain();
    keychain.store(&named, "LosOS", &kept.to_string()).unwrap();
}

#[test]
fn a_restart_goes_on_with_the_new_password() {
    let pair = Pair::new();
    let syncing = Syncing::build()
        .url(pair.cloud().url().clone())
        .folder(pair.folder())
        .keychain(Arc::new(PrivateFiles::new(pair.dir().path())))
        .done();
    keep(&syncing, &pair, "secret");
    syncing.folder().want(true).unwrap();
    pair.set("one.txt", "one");
    let running = syncing.clone();
    let worker = std::thread::spawn(move || running.watch(|| true, |_| {}));
    assert!(arrives(&pair, "one.txt"));
    // The box revokes the old password as it makes the new one.
    syncing.folder().want(false).unwrap();
    pair.cloud().shelf().set_password("newer".into());
    pair.set("two.txt", "two");
    keep(&syncing, &pair, "newer");
    syncing.folder().want(true).unwrap();
    // The second one started either takes over or leaves it to the first.
    let second = syncing.clone();
    let second = std::thread::spawn(move || second.watch(|| true, |_| {}));
    assert!(arrives(&pair, "two.txt"));
    syncing.folder().want(false).unwrap();
    let ended = [worker, second].map(|thread| thread.join().unwrap());
    assert!(ended.iter().any(Result::is_ok), "{ended:?}");
}
