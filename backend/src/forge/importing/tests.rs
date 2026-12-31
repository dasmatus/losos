use super::under_way::UnderWay;

#[test]
fn deleting_a_repository_calls_its_import_off_and_no_other() {
    let under_way = UnderWay::default();
    let (one, two) = (under_way.begin(1), under_way.begin(2));
    under_way.call_off(1);
    assert!(one.is_called_off());
    assert!(!two.is_called_off());
}

#[test]
fn an_import_that_ends_late_leaves_the_next_one_with_its_id_alone() {
    let under_way = UnderWay::default();
    let old = under_way.begin(1);
    under_way.call_off(1);
    let new = under_way.begin(1);
    under_way.end(1, &old);
    under_way.call_off(1);
    assert!(new.is_called_off(), "the new one can still be stopped");
}
