use super::*;
use losos_forge_core::tracker::records::Activity;
use losos_forge_core::tracker::Patch;

#[test]
fn a_project_starts_with_a_workflow_and_numbers_its_issues() {
    let (s, matus, _) = store();
    let p = s
        .create_project("LOS", "LosOS", "", "", "private", Some(matus.id()))
        .unwrap();
    let flow = s.workflow(p.id()).unwrap();
    assert_eq!(
        flow.iter().map(|s| s.name().as_str()).collect::<Vec<_>>(),
        [
            "Backlog",
            "Todo",
            "In Progress",
            "In Review",
            "Done",
            "Canceled"
        ]
    );
    let a = s
        .create_ticket(
            p.id(),
            &NewTicket::default().with_title("One".into()),
            &Actor::of(&matus),
        )
        .unwrap();
    let b = s
        .create_ticket(
            p.id(),
            &NewTicket::default().with_title("Two".into()),
            &Actor::of(&matus),
        )
        .unwrap();
    assert_eq!((a.key().as_str(), b.key().as_str()), ("LOS-1", "LOS-2"));
    assert_eq!(*a.state().name(), "Todo");
    assert!(b.sort() < a.sort(), "new issues go on top");
    assert!(s
        .create_project("LOS", "Again", "", "", "private", None)
        .unwrap_err()
        .downcast_ref::<crate::forge::db::Exists>()
        .is_some());
}

#[test]
fn changes_are_history_and_reach_the_people_who_follow() {
    let (s, matus, eva) = store();
    let p = s
        .create_project("LOS", "LosOS", "", "", "private", Some(matus.id()))
        .unwrap();
    let t = s
        .create_ticket(
            p.id(),
            &NewTicket::default().with_title("Backups".into()),
            &Actor::of(&matus),
        )
        .unwrap();
    let done = s.first_state(p.id(), Category::Done).unwrap().unwrap();
    let bug = s.ensure_label(p.id(), "bug", "#f00").unwrap();
    let changed = s
        .change_ticket(
            t.id(),
            &Change::default()
                .with_assignee_id(Patch::Set(eva.id()))
                .with_priority(Some(1))
                .with_add_labels(vec![bug])
                .with_due(Patch::Set("2026-11-01".into())),
            &Actor::of(&matus),
        )
        .unwrap();
    assert_eq!(changed, ["priority", "assignee", "due", "labels"]);
    // Eva was given it: she hears of it and follows it.
    let inbox = s.inbox(eva.id(), 10).unwrap();
    assert_eq!(inbox.len(), 1);
    assert_eq!(*inbox[0].kind(), "assigned");
    s.change_ticket(
        t.id(),
        &Change::default().with_state_id(Some(done.id())),
        &Actor::of(&eva),
    )
    .unwrap();
    let t = s.ticket_by_id(t.id()).unwrap().unwrap();
    assert_eq!(t.state().category(), Category::Done);
    assert!(t.completed_at().is_some());
    assert_eq!(*t.labels()[0].name(), "bug");
    // Matus made it and hears that Eva finished it; Eva hears nothing of her own.
    assert_eq!(*s.inbox(matus.id(), 10).unwrap()[0].kind(), "state");
    assert_eq!(s.unread(eva.id()).unwrap(), 1);
    let kinds: Vec<String> = s
        .ticket_activity(t.id())
        .unwrap()
        .into_iter()
        .map(Activity::into_kind)
        .collect();
    assert_eq!(
        kinds,
        [
            "created",
            "priority",
            "assignee",
            "due",
            "label_added",
            "state"
        ]
    );
}

#[test]
fn mentions_follow_and_comments_reach_followers() {
    let (s, matus, eva) = store();
    let p = s
        .create_project("LOS", "LosOS", "", "", "internal", Some(matus.id()))
        .unwrap();
    let t = s
        .create_ticket(
            p.id(),
            &NewTicket::default().with_title("Disk".into()),
            &Actor::of(&matus),
        )
        .unwrap();
    s.comment_ticket(t.id(), "@eva can you look?", &Actor::of(&matus))
        .unwrap();
    assert_eq!(*s.inbox(eva.id(), 5).unwrap()[0].kind(), "mention");
    assert_eq!(s.subscribers(t.id()).unwrap(), ["eva", "matus"]);
    s.comment_ticket(t.id(), "On it.", &Actor::of(&eva))
        .unwrap();
    assert_eq!(*s.inbox(matus.id(), 5).unwrap()[0].kind(), "comment");
    assert_eq!(s.ticket_by_id(t.id()).unwrap().unwrap().comments(), 2);
}
