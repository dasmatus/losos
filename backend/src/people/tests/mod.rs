use super::*;
mod addresses;
mod removal;
mod self_service;

fn people() -> (assert_fs::TempDir, People) {
    let dir = assert_fs::TempDir::new().unwrap();
    let p = People::new(dir.path().join("users.yml"), None);
    (dir, p)
}

#[test]
fn a_disabled_person_is_nobody_until_enabled() {
    let (_d, p) = people();
    let pw = Secret::new("Correct-Horse-Battery-9");
    p.add("ada", "Ada", "", &pw, &[ADMINS, OWNER]).unwrap();
    p.add("bob", "Bob", "", &pw, &[ADMINS]).unwrap();
    p.add("eva", "Eva", "", &pw, &["losos-account"]).unwrap();
    p.set_disabled("eva", true, Some("bob")).unwrap();
    assert!(p.get("eva").unwrap().is_none());
    assert!(!p.check_password("eva", &pw).unwrap());
    p.set_disabled("eva", false, None).unwrap();
    assert!(p.get("eva").unwrap().is_some());
    let refused = |r: anyhow::Result<()>| r.unwrap_err().downcast::<Refused>().unwrap();
    assert_eq!(
        refused(p.set_disabled("ada", true, Some("bob"))),
        Refused::Owner("ada".into())
    );
    assert_eq!(
        refused(p.set_disabled("bob", true, Some("bob"))),
        Refused::Yourself
    );
    assert_eq!(
        refused(p.set_disabled("zed", true, None)),
        Refused::Unknown("zed".into())
    );
}

#[test]
fn a_group_is_added_once_and_an_unknown_person_is_an_error() {
    let (_d, p) = people();
    let s = Secret::new("correct horse battery");
    p.add("matus", "", "", &s, &[ADMINS]).unwrap();
    p.ensure_group("matus", OWNER).unwrap();
    let before = std::fs::read(p.path()).unwrap();
    p.ensure_group("matus", OWNER).unwrap();
    assert_eq!(
        std::fs::read(p.path()).unwrap(),
        before,
        "a second call wrote"
    );
    assert_eq!(*p.get("matus").unwrap().unwrap().groups(), [ADMINS, OWNER]);
    assert!(p.ensure_group("nobody", OWNER).is_err());
}

#[test]
fn the_first_admin_is_found_and_a_name_is_taken_once() {
    let (_d, p) = people();
    assert!(!p.has_admin().unwrap());
    let s = Secret::new("correct horse battery");
    p.add("matus", "Matus", "matus@losos.local", &s, &[ADMINS])
        .unwrap();
    assert!(p.has_admin().unwrap());
    let who = p.get("matus").unwrap().unwrap();
    assert!(who.is_admin());
    assert_eq!(*who.display_name(), "Matus");
    assert!(p.add("matus", "", "", &s, &[]).is_err());
    assert!(p.get("nobody").unwrap().is_none());
}

#[test]
fn the_file_is_what_authelias_file_backend_reads() {
    let (_d, p) = people();
    let s = Secret::new("correct horse battery");
    p.add("eva", "", "eva@losos.local", &s, &["losos-backup"])
        .unwrap();
    let v: serde_json::Value = serde_json::from_slice(&std::fs::read(p.path()).unwrap()).unwrap();
    let eva = &v["users"]["eva"];
    assert_eq!(eva["displayname"], "eva");
    assert_eq!(eva["disabled"], false);
    assert_eq!(eva["groups"][0], "losos-backup");
    assert!(eva["password"].as_str().unwrap().starts_with("$argon2id$"));
}

#[test]
fn a_new_password_replaces_the_old_one() {
    let (_d, p) = people();
    let old_password = format!(
        "test-old-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    );
    let new_password = format!(
        "test-new-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    );
    let old = Secret::new(&old_password);
    let new = Secret::new(&new_password);
    p.add("eva", "", "", &old, &[]).unwrap();
    p.set_password("eva", &new).unwrap();
    let v: serde_json::Value = serde_json::from_slice(&std::fs::read(p.path()).unwrap()).unwrap();
    let h = v["users"]["eva"]["password"].as_str().unwrap();
    assert!(verify_password(h, &new) && !verify_password(h, &old));
}

/// A password made up at run time, so no literal reaches a hash.
fn a_password() -> Secret {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    Secret::new(&format!("test-{nanos}"))
}

fn refusal(e: anyhow::Error) -> Refused {
    e.downcast::<Refused>().expect("a refusal")
}
