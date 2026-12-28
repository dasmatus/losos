use super::*;
use crate::tracker::sample::Sample;
use alloc::vec;

fn page(reader: Option<&str>) -> IssuePage<'_> {
    IssuePage::new(json!({ "key": "LOS" }), Permission::Write)
        .with_comments(vec![Sample::comment(1, "Hm.")])
        .with_children(vec![Sample::ticket(5)])
        .with_subscribers(vec!["Eva".into()])
        .with_reader(reader)
}

#[test]
fn the_reader_sees_whether_they_follow_it() {
    let issues = Issues::new("/repos");
    let shown = |reader| page(reader).show(issues, &Sample::ticket(4));
    assert_eq!(shown(Some("eva"))["subscribed"], true);
    assert_eq!(shown(Some("matus"))["subscribed"], false);
    assert_eq!(shown(None)["subscribed"], false);
    assert_eq!(shown(None)["permission"], "write");
    assert_eq!(shown(None)["children"][0]["url"], "/repos/issues/LOS-5");
}

#[test]
fn a_parent_is_named_only_when_there_is_one() {
    let issues = Issues::new("/repos");
    let mut ticket = Sample::ticket(4);
    let mut page = page(None);
    assert_eq!(page.show(issues, &ticket).get("parent"), None);
    ticket.set_parent_id(Some(3));
    assert_eq!(page.show(issues, &ticket).get("parent"), Some(&Value::Null));
    page.parent = Some(Sample::ticket(3));
    assert_eq!(page.show(issues, &ticket)["parent"]["key"], "LOS-3");
}
