use super::super::fixtures::Garden;
use super::*;

#[test]
fn an_ask_id_is_checked() {
    let id = Stamp::id_of([0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 255]);
    assert_eq!(id, "000102030405060708090aff");
    assert!(Job::valid_id(&id));
    assert!(!Job::valid_id("../../../etc"));
}

#[test]
fn a_job_knows_where_it_came_from() {
    let mention = Garden::ask(1, "tag-losos-tag", "hi");
    assert_eq!(mention.origin, Origin::Mention);
    assert_eq!(mention.state, Progress::Queued);
    assert_eq!(mention.handoffs, 0);
}
