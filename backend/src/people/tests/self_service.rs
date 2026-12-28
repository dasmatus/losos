use super::*;

#[test]
fn a_person_sets_their_own_name_within_limits() {
    let (_d, p) = people();
    let s = a_password();
    p.add("eva", "", "eva@box.local", &s, &[]).unwrap();
    p.set_display_name("eva", " Eva Novak ").unwrap();
    let eva = p.list().unwrap().remove(0);
    assert_eq!(
        (eva.display_name().as_str(), eva.email().as_str()),
        ("Eva Novak", "eva@box.local")
    );
    for name in ["", "Eva\nNovak"] {
        let e = p.set_display_name("eva", name).unwrap_err();
        assert!(e.downcast_ref::<BadDetails>().is_some(), "{name:?}");
    }
    assert!(p.check_password("eva", &s).unwrap());
    assert!(!p
        .check_password("eva", &Secret::new("something else"))
        .unwrap());
    assert!(!p.check_password("nobody", &s).unwrap());
}

#[test]
fn access_replaces_the_access_groups_and_keeps_the_rest() {
    let (_d, p) = people();
    let s = a_password();
    p.add("matus", "", "", &s, &[ADMINS, OWNER]).unwrap();
    p.add("eva", "", "", &s, &["losos-backup", "family"])
        .unwrap();
    p.set_access(
        "eva",
        &["losos-storage".into(), VIEWERS.into()],
        Some("matus"),
    )
    .unwrap();
    assert_eq!(
        *p.get("eva").unwrap().unwrap().groups(),
        ["family", "losos-storage", VIEWERS]
    );
    assert_eq!(
        refusal(p.set_access("matus", &[], Some("eva")).unwrap_err()),
        Refused::Owner("matus".into())
    );
    assert_eq!(
        refusal(p.set_access("eva", &[], Some("eva")).unwrap_err()),
        Refused::Yourself
    );
    assert_eq!(
        refusal(p.set_access("nobody", &[], None).unwrap_err()),
        Refused::Unknown("nobody".into())
    );
    let (_d2, q) = people();
    q.add("solo", "", "", &s, &[ADMINS]).unwrap();
    assert_eq!(
        refusal(q.set_access("solo", &[], None).unwrap_err()),
        Refused::LastAdmin
    );
}

#[test]
fn a_taken_name_is_a_refusal() {
    let (_d, p) = people();
    let s = a_password();
    p.add("eva", "", "", &s, &[]).unwrap();
    assert_eq!(
        refusal(p.add("eva", "", "", &s, &[]).unwrap_err()),
        Refused::Taken("eva".into())
    );
}
