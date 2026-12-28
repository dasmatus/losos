use super::*;

#[test]
fn a_removed_person_leaves_nothing_behind() {
    let (_d, p) = store();
    p.set_age("ana", Some(Age::Adult)).unwrap();
    p.order_started("ana", order()).unwrap();
    p.forget("ana").unwrap();
    assert_eq!(p.get("ana").unwrap(), Settings::default());
    assert_eq!(p.order_stage(order(), "done").unwrap(), None);
}
