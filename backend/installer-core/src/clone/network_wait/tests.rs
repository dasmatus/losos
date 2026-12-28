use super::NetworkWait;
use core::time::Duration;

#[test]
fn the_limit_is_ten_minutes_unless_set() {
    assert_eq!(NetworkWait::limit(None), Duration::from_secs(600));
    assert_eq!(NetworkWait::limit(Some("5")), Duration::from_secs(5));
    assert_eq!(NetworkWait::limit(Some("0")), Duration::ZERO);
    assert_eq!(NetworkWait::limit(Some("soon")), Duration::from_secs(600));
}

#[test]
fn it_speaks_at_first_and_every_half_minute() {
    let mut wait = NetworkWait::new("git.test", Duration::from_secs(60));
    assert_eq!(wait.resolved(), None);
    let first = wait.unresolved(Duration::from_secs(4)).unwrap().unwrap();
    assert_eq!(
        first,
        "losos-install: waiting for network (git.test does not resolve yet, 4s so far). \
         Plug in a cable; for Wi-Fi press Ctrl-C, run nmtui, then run losos-install"
    );
    assert_eq!(wait.unresolved(Duration::from_secs(6)), Ok(None));
    assert_eq!(wait.unresolved(Duration::from_secs(29)), Ok(None));
    assert!(matches!(
        wait.unresolved(Duration::from_secs(31)),
        Ok(Some(_))
    ));
    assert_eq!(wait.unresolved(Duration::from_secs(32)), Ok(None));
    assert_eq!(
        wait.resolved().as_deref(),
        Some("losos-install: network is up, git.test resolves")
    );
}

#[test]
fn it_gives_up_when_the_time_is_up() {
    let mut wait = NetworkWait::new("git.test", Duration::from_secs(60));
    assert_eq!(
        wait.unresolved(Duration::from_secs(60)).unwrap_err(),
        "no network: git.test did not resolve within 60s. Plug in a network \
         cable, or run nmtui to join Wi-Fi, then run losos-install again"
    );
}
