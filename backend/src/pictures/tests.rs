use super::*;
use serde_json::json;
#[cfg(test)]
mod removal;

fn store() -> (assert_fs::TempDir, Pictures) {
    let dir = assert_fs::TempDir::new().unwrap();
    let pictures = Pictures::new(dir.path().join("pictures.json"));
    (dir, pictures)
}

fn refused(e: anyhow::Error) -> Refused {
    e.downcast::<Refused>().unwrap()
}

fn order() -> &'static str {
    "0123456789abcdef0123456789abcdef"
}

#[test]
fn a_new_person_has_every_picture_blurred_and_nothing_stored() {
    let (_d, p) = store();
    let s = p.get("ana").unwrap();
    assert_eq!(s.blur(), Blur::Everyone);
    assert!(!s.nudity_check());
    assert!(s.details_check());
    assert_eq!(s.render()["mayShowAll"], json!(false));
    assert!(!p.file.exists());
}

#[test]
fn showing_every_picture_needs_the_adult_mark() {
    let (_d, p) = store();
    let nobody = Change::default().with_blur(Some(Blur::Nobody));
    assert_eq!(
        refused(p.set("ana", &nobody).unwrap_err()),
        Refused::NotAdult
    );
    p.set_age("ana", Some(Age::Adult)).unwrap();
    assert_eq!(p.set("ana", &nobody).unwrap().blur(), Blur::Nobody);
    // The mark taken back: the stored choice no longer counts.
    p.set_age("ana", None).unwrap();
    assert_eq!(p.get("ana").unwrap().blur(), Blur::Everyone);
}

#[test]
fn a_child_keeps_the_warning_and_the_blur() {
    let (_d, p) = store();
    p.set_age("tom", Some(Age::Child)).unwrap();
    let s = p.get("tom").unwrap();
    assert!(s.nudity_check());
    let off = Change::default().with_nudity_check(Some(false));
    assert_eq!(refused(p.set("tom", &off).unwrap_err()), Refused::Child);
    let quiet = Change::default().with_details_check(Some(false));
    assert_eq!(refused(p.set("tom", &quiet).unwrap_err()), Refused::Child);
    assert!(p.get("tom").unwrap().details_check());
    let strangers = Change::default().with_blur(Some(Blur::Strangers));
    assert_eq!(p.set("tom", &strangers).unwrap().blur(), Blur::Strangers);
}

#[test]
fn a_finished_binance_purchase_marks_whoever_started_it() {
    let (_d, p) = store();
    p.order_started("ana", order()).unwrap();
    assert_eq!(p.order_stage(order(), "paying").unwrap(), None);
    assert_eq!(
        p.order_stage(order(), "done").unwrap().as_deref(),
        Some("ana")
    );
    let mark = p.get("ana").unwrap().age().unwrap();
    assert_eq!((mark.age(), mark.by()), (Age::Adult, By::Binance));
    // Asked again, the order is gone and nothing changes.
    assert_eq!(p.order_stage(order(), "done").unwrap(), None);
}

#[test]
fn coins_kept_on_binance_count_and_a_failed_order_does_not() {
    let (_d, p) = store();
    p.order_started("ana", order()).unwrap();
    p.order_started("bo", &order().replace('0', "1")).unwrap();
    assert_eq!(
        p.order_stage(order(), "kept").unwrap().as_deref(),
        Some("ana")
    );
    assert_eq!(
        p.order_stage(&order().replace('0', "1"), "failed").unwrap(),
        None
    );
    assert!(p.get("bo").unwrap().age().is_none());
}

#[test]
fn an_order_nobody_here_started_marks_nobody() {
    let (_d, p) = store();
    assert_eq!(p.order_stage(order(), "done").unwrap(), None);
    assert!(p.marks().unwrap().is_empty());
}

#[test]
fn a_purchase_never_overrules_an_administrators_child_mark() {
    let (_d, p) = store();
    p.set_age("tom", Some(Age::Child)).unwrap();
    p.order_started("tom", order()).unwrap();
    assert_eq!(p.order_stage(order(), "done").unwrap(), None);
    assert!(p.get("tom").unwrap().is_child());
}

#[test]
fn trusted_people_are_folded_kept_once_and_shown_at_once() {
    let (_d, p) = store();
    p.trust("ana", "@Bo:Box.local", true).unwrap();
    p.trust("ana", "@bo:box.local", true).unwrap();
    let s = p.trust("ana", "Eva@Example.org", true).unwrap();
    assert_eq!(*s.trusted(), vec!["@bo:box.local", "eva@example.org"]);
    assert_eq!(s.shown_because("@BO:box.local", || false), Some("trusted"));
    let s = p.trust("ana", "eva@example.org", false).unwrap();
    assert_eq!(*s.trusted(), vec!["@bo:box.local"]);
}

#[test]
fn what_is_not_an_id_is_refused_in_words() {
    let (_d, p) = store();
    let said = p.trust("ana", "nobody", true).unwrap_err();
    assert!(said.downcast_ref::<BadDetails>().is_some(), "{said}");
    assert!(!p.file.exists());
}
