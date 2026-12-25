use super::*;
use crate::tracker::sample::Sample;

fn pages() -> Issues<'static> {
    Issues { base: "/repos" }
}

#[test]
fn an_issue_carries_its_address() {
    let ticket = Sample::ticket(4);
    assert_eq!(pages().issue(&ticket)["url"], "/repos/issues/LOS-4");
    assert_eq!(pages().list(&[ticket])[0]["title"], "Issue 4");
}

#[test]
fn a_relation_shows_the_other_issue_short() {
    let relation = Relation::build()
        .id(9)
        .kind("blocks".into())
        .other_id(4)
        .done();
    let shown = pages().relation(&relation, &Sample::ticket(4));
    assert_eq!(
        (&shown["id"], &shown["kind"]),
        (&json!(9), &json!("blocks"))
    );
    assert_eq!(shown["issue"]["key"], "LOS-4");
    assert_eq!(shown["issue"]["body"], Value::Null);
}

#[test]
fn a_link_goes_to_its_pull_request_or_commit() {
    let url = |kind: &str| {
        let link = Link::build()
            .id(1)
            .kind(kind.into())
            .owner("eva".into())
            .repo("site".into())
            .target("7".into())
            .title(String::new())
            .actor(String::new())
            .closes(false)
            .created(String::new())
            .done();
        pages().link(&link)["url"].clone()
    };
    assert_eq!(url("pull"), "/repos/eva/site/pulls/7");
    assert_eq!(url("commit"), "/repos/eva/site/commits?sha=7");
}

#[test]
fn an_inbox_line_brings_its_issue() {
    let item = InboxItem::build()
        .id(1)
        .ticket_id(4)
        .kind("assigned".into())
        .actor("eva".into())
        .detail(Value::Null)
        .created(String::new())
        .read(false)
        .done();
    let shown = pages().inbox(&item, &Sample::ticket(4));
    assert_eq!(shown["kind"], "assigned");
    assert_eq!(shown["issue"]["url"], "/repos/issues/LOS-4");
}
