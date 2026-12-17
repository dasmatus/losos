use super::*;

#[test]
fn keys_come_from_names() {
    assert_eq!(key_for("losos"), "LOS");
    assert_eq!(key_for("losos-config"), "LC");
    assert_eq!(key_for("Backup scripts for the box"), "BSFT");
    assert_eq!(key_for("myProject"), "MP");
    assert_eq!(key_for("x"), "XX");
    assert_eq!(key_for("42"), "ISS");
    assert_eq!(key_for("Zahrada"), "ZAH");
}

#[test]
fn keys_parse() {
    assert_eq!(parse_key("LOS-12"), Some(("LOS".into(), 12)));
    assert_eq!(parse_key("los-3"), Some(("LOS".into(), 3)));
    assert_eq!(parse_key("LOS-0"), None);
    assert_eq!(parse_key("L-1"), None);
    assert_eq!(parse_key("LOS12"), None);
    assert_eq!(parse_key("1AB-2"), None);
}

#[test]
fn priorities_sort_urgent_first_none_last() {
    let mut ps = vec![0, 4, 1, 3, 2];
    ps.sort_by_key(|p| priority_rank(*p));
    assert_eq!(ps, vec![1, 2, 3, 4, 0]);
}

#[test]
fn dates_are_days() {
    assert!(valid_date("2026-10-22"));
    assert!(!valid_date("2026-13-01"));
    assert!(!valid_date("2026-10-22T00:00"));
}
