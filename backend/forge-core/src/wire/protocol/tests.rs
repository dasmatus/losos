use super::*;

#[test]
fn protocol_v2_is_seen_and_odd_values_dropped() {
    assert!(Protocol::wants_v2(Some("version=2")));
    assert!(Protocol::wants_v2(Some("object-format=sha1:version=2")));
    assert!(!Protocol::wants_v2(Some("version=1")));
    assert!(!Protocol::wants_v2(None));
    assert_eq!(Protocol::clean("version=2").as_deref(), Some("version=2"));
    assert_eq!(Protocol::clean("version=2\nX=1"), None);
    assert_eq!(Protocol::clean("$(reboot)"), None);
    assert_eq!(Protocol::clean(""), None);
}

#[test]
fn a_gzipped_body_is_known_by_either_name() {
    assert!(Protocol::is_gzip("gzip"));
    assert!(Protocol::is_gzip("X-GZIP"));
    assert!(!Protocol::is_gzip("br"));
}
