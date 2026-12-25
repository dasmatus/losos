use super::*;
use losos_forge_core::tracker::Patch;

#[test]
fn relations_read_from_both_ends_and_a_duplicate_is_canceled() {
    let (s, m, _) = store();
    let project = s
        .create_project("LOS", "LosOS", "", "", "private", Some(m.id()))
        .unwrap();
    let mk = |title: &str| {
        s.create_ticket(
            project.id(),
            &NewTicket::default().with_title(title.into()),
            &Actor::of(&m),
        )
        .unwrap()
    };
    let (a, b, third) = (mk("a"), mk("b"), mk("c"));
    s.relate(a.id(), "blocks", b.id(), &Actor::of(&m)).unwrap();
    assert_eq!(*s.relations(b.id()).unwrap()[0].kind(), "blocked_by");
    s.relate(third.id(), "duplicates", a.id(), &Actor::of(&m))
        .unwrap();
    assert_eq!(
        s.ticket_by_id(third.id())
            .unwrap()
            .unwrap()
            .state()
            .category(),
        Category::Canceled
    );
    assert_eq!(*s.relations(a.id()).unwrap()[1].kind(), "duplicated_by");
}

#[test]
fn no_issue_is_its_own_ancestor() {
    let (s, matus, _) = store();
    let p = s
        .create_project("LOS", "LosOS", "", "", "private", Some(matus.id()))
        .unwrap();
    let a = s
        .create_ticket(
            p.id(),
            &NewTicket::default().with_title("a".into()),
            &Actor::of(&matus),
        )
        .unwrap();
    let b = s
        .create_ticket(
            p.id(),
            &NewTicket::default()
                .with_title("b".into())
                .with_parent_id(Some(a.id())),
            &Actor::of(&matus),
        )
        .unwrap();
    assert_eq!(s.ticket_by_id(a.id()).unwrap().unwrap().children(), 1);
    assert!(s
        .change_ticket(
            a.id(),
            &Change::default().with_parent_id(Patch::Set(b.id())),
            &Actor::of(&matus)
        )
        .is_err());
}

#[test]
fn moving_takes_the_new_projects_number_and_state() {
    let (s, matus, _) = store();
    let a = s
        .create_project("LOS", "LosOS", "", "", "private", Some(matus.id()))
        .unwrap();
    let b = s
        .create_project("WEB", "Web", "", "", "private", Some(matus.id()))
        .unwrap();
    let t = s
        .create_ticket(
            a.id(),
            &NewTicket::default().with_title("x".into()),
            &Actor::of(&matus),
        )
        .unwrap();
    let label = s.ensure_label(a.id(), "bug", "").unwrap();
    s.change_ticket(
        t.id(),
        &Change::default().with_add_labels(vec![label]),
        &Actor::of(&matus),
    )
    .unwrap();
    s.move_ticket(t.id(), b.id(), &Actor::of(&matus)).unwrap();
    let t = s.ticket_by_id(t.id()).unwrap().unwrap();
    assert_eq!(*t.key(), "WEB-1");
    assert_eq!(*t.state().name(), "Todo");
    assert_eq!(*t.labels()[0].name(), "bug");
    assert_ne!(t.labels()[0].id(), label);
}

#[test]
fn a_repository_issue_takes_the_repositorys_next_number() {
    let (s, m, _) = store();
    let repo = s
        .create_repo(
            m.id(),
            "site",
            "",
            crate::forge::db::Visibility::Private,
            "main",
            None,
        )
        .unwrap();
    s.create_issue(
        repo.id(),
        m.id(),
        "A pull request",
        "",
        Some(("fix", "main")),
    )
    .unwrap();
    let p = s
        .create_project("SITE", "site", "", "", "private", Some(m.id()))
        .unwrap();
    s.link_repo(p.id(), repo.id(), true).unwrap();
    let t = s
        .create_ticket(
            p.id(),
            &NewTicket::default()
                .with_title("Broken".into())
                .with_repo_id(Some(repo.id())),
            &Actor::of(&m),
        )
        .unwrap();
    assert_eq!(t.repo().as_ref().unwrap().number(), 2);
    assert_eq!(
        s.ticket_of_repo(repo.id(), 2).unwrap().unwrap().id(),
        t.id()
    );
    // The repository's own row says what the issue says.
    let done = s.first_state(p.id(), Category::Done).unwrap().unwrap();
    s.change_ticket(
        t.id(),
        &Change::default()
            .with_state_id(Some(done.id()))
            .with_title(Some("Fixed".into())),
        &Actor::of(&m),
    )
    .unwrap();
    let row = s.issue(repo.id(), 2).unwrap().unwrap();
    assert!(row.closed());
    assert_eq!(*row.title(), "Fixed");
    // The next pull request comes after it.
    let pr = s
        .create_issue(repo.id(), m.id(), "Another", "", Some(("b", "main")))
        .unwrap();
    assert_eq!(pr.number(), 3);
}
