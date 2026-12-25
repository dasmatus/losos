use super::Daemon;

#[test]
fn a_refusal_gives_its_reason() {
    assert_eq!(Daemon::reason(br#"{"error":"too big"}"#), "too big");
    assert_eq!(Daemon::reason(b"no such page"), "no such page");
    assert_eq!(Daemon::reason(br#"{"error":5}"#), r#"{"error":5}"#);
    assert_eq!(Daemon::refusal(500, b"oh"), "the daemon answered 500: oh");
}

#[test]
fn only_a_plain_yes_stops_the_job() {
    assert!(Daemon::stops(br#"{"stop":true}"#).unwrap());
    assert!(!Daemon::stops(br#"{"stop":"yes"}"#).unwrap());
    assert!(!Daemon::stops(b"{}").unwrap());
    assert!(Daemon::stops(b"").is_err());
}
