//! The file, the lock and the hash; the rules are tested in
//! `losos-owner-core`.

use super::*;

fn store() -> (tempfile::TempDir, Schizo) {
    let dir = tempfile::tempdir().unwrap();
    let schizo = Schizo::new(dir.path().join("schizo.json"));
    (dir, schizo)
}

fn code(text: &str) -> Secret {
    Secret::new(text)
}

fn check_in(schizo: &Schizo, id: &str, now: u64) -> Policy {
    schizo.policy(id, id, None, None, now).unwrap()
}

#[test]
fn an_unreadable_file_closes_the_market() {
    let (dir, schizo) = store();
    assert!(!schizo.on(), "no file yet is off");
    std::fs::write(dir.path().join("schizo.json"), "not json").unwrap();
    assert!(schizo.on());
}

#[test]
fn a_refused_code_changes_nothing_and_keeps_its_reason() {
    let (_dir, schizo) = store();
    let refused = |duress: Option<&Secret>| {
        let is_password = |code: &Secret| code.expose() == "hunter22";
        let error = schizo.set(true, true, duress, is_password, 1).unwrap_err();
        error.downcast::<Refused>().unwrap()
    };
    assert_eq!(refused(None), Refused::DuressMissing);
    assert_eq!(refused(Some(&code("12345"))), Refused::DuressLength);
    assert_eq!(refused(Some(&code("hunter22"))), Refused::DuressIsPassword);
    assert!(!schizo.on(), "nothing changed");
}

#[test]
fn the_code_is_kept_as_a_hash_and_starts_the_order_that_waits() {
    use std::os::unix::fs::PermissionsExt;
    let (dir, schizo) = store();
    schizo
        .set(true, true, Some(&code("482916")), |_| false, 5)
        .unwrap();
    assert!(schizo.on());
    let kept = std::fs::metadata(dir.path().join("schizo.json")).unwrap();
    assert_eq!(kept.permissions().mode() & 0o777, 0o600);
    let hash = check_in(&schizo, "a", 6)
        .into_duress()
        .expect("the hash, while full");
    assert!(crate::people::verify_password(&hash, &code("482916")));
    check_in(&schizo, "c", 6);
    let report = |text: &str| schizo.report("a", &code(text), 7).unwrap();
    assert_eq!(report("000000"), Reported::Wrong);
    assert_eq!(report("482916"), Reported::Wipe);
    assert_eq!(report("482916"), Reported::Already);
    let order = check_in(&schizo, "c", 8)
        .wipe()
        .clone()
        .expect("the order waited");
    assert!(order.starts_with("wipe_") && order.len() == 21, "{order}");
    assert_eq!(schizo.waiting().unwrap(), ["c"]);
    assert!(schizo.ack("c", &order, 9).unwrap());
    assert_eq!(schizo.waiting().unwrap().len(), 0);
}
