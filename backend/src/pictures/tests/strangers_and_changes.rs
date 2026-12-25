use super::*;

#[test]
fn strangers_blurs_only_people_the_box_does_not_know() {
    let s = Settings {
        blur: Blur::Strangers,
        ..Settings::default()
    };
    assert_eq!(shown_because(&s, "@bo:box.local", || true), Some("known"));
    assert_eq!(shown_because(&s, "@bo:elsewhere.org", || false), None);
    let everyone = Settings::default();
    assert_eq!(
        shown_because(&everyone, "@bo:box.local", || panic!("not asked")),
        None
    );
}

#[test]
fn changes_are_read_strictly() {
    assert_eq!(
        parse_change(&json!({"blur": "strangers", "nudityCheck": true})).unwrap(),
        Change {
            blur: Some(Blur::Strangers),
            nudity_check: Some(true),
            details_check: None,
        }
    );
    assert_eq!(
        parse_change(&json!({"detailsCheck": false, "blur": null}))
            .unwrap()
            .details_check,
        Some(false)
    );
    assert!(parse_change(&json!({"blur": "some"})).is_err());
    assert!(parse_change(&json!({"nudityCheck": "yes"})).is_err());
    assert!(parse_change(&json!({"age": "adult"})).is_err());
    assert!(parse_change(&json!([])).is_err());
}

#[test]
fn a_removed_person_leaves_nothing_behind() {
    let (_d, p) = store();
    p.set_age("ana", Some(Age::Adult)).unwrap();
    p.order_started("ana", ORDER).unwrap();
    p.forget("ana").unwrap();
    assert_eq!(p.get("ana").unwrap(), Settings::default());
    assert_eq!(p.order_stage(ORDER, "done").unwrap(), None);
}
