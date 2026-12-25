use super::super::store::{Actor, NewTicket};
use super::*;
use crate::forge::db::Visibility;

#[test]
fn repository_issues_become_tracker_issues_once() {
    let s = Store::in_memory().unwrap();
    let matus = s.ensure_user("matus", "", "").unwrap();
    let eva = s.ensure_user("eva", "", "").unwrap();
    let repo = s
        .create_repo(
            matus.id(),
            "losos",
            "The box",
            Visibility::Private,
            "main",
            None,
        )
        .unwrap();
    {
        let conn = s.conn();
        conn.execute_batch(&format!(
            "INSERT INTO issues (repo_id, number, poster_id, title, body, closed, created, updated, closed_at)
             VALUES ({r}, 12, {matus}, 'Fix the backup script', 'It stops at 3 GiB.', 0,
                     '2026-10-01T10:00:00Z', '2026-10-02T10:00:00Z', NULL),
                    ({r}, 13, {matus}, 'Old one', '', 1, '2026-09-01T10:00:00Z', '2026-09-03T10:00:00Z',
                     '2026-09-03T10:00:00Z');
             INSERT INTO issues (repo_id, number, poster_id, title, is_pull, created, updated)
             VALUES ({r}, 14, {matus}, 'A pull request', 1, '2026-10-01T10:00:00Z', '2026-10-01T10:00:00Z');
             INSERT INTO labels (repo_id, name, color) VALUES ({r}, 'bug', 'ee0701');
             INSERT INTO issue_labels (issue_id, label_id)
               SELECT i.id, l.id FROM issues i, labels l WHERE i.number = 12;
             INSERT INTO issue_assignees (issue_id, user_id) SELECT id, {eva} FROM issues WHERE number = 12;
             INSERT INTO issue_comments (issue_id, poster_id, body, created, updated)
               SELECT id, {eva}, 'Seen it too.', '2026-10-01T11:00:00Z', '2026-10-01T11:00:00Z'
               FROM issues WHERE number = 12;",
            r = repo.id(),
            matus = matus.id(),
            eva = eva.id()
        ))
        .unwrap();
    }
    assert_eq!(adopt_repo_issues(&s).unwrap(), 2);
    assert_eq!(
        adopt_repo_issues(&s).unwrap(),
        0,
        "the second time changes nothing"
    );
    let p = s.project_of_repo(repo.id()).unwrap().unwrap();
    assert_eq!(*p.key(), "LOS");
    assert_eq!(p.lead().as_deref(), Some("matus"));
    let t = s.ticket("LOS", 12).unwrap().unwrap();
    assert_eq!(*t.title(), "Fix the backup script");
    assert_eq!(*t.state().name(), "Todo");
    assert_eq!(t.assignee().as_deref(), Some("eva"));
    assert_eq!(*t.labels()[0].name(), "bug");
    assert_eq!(*t.labels()[0].color(), "#ee0701");
    assert_eq!(t.repo().as_ref().unwrap().number(), 12);
    assert_eq!(*t.created(), "2026-10-01T10:00:00Z");
    assert_eq!(*s.ticket_comments(t.id()).unwrap()[0].author(), "eva");
    let old = s.ticket("LOS", 13).unwrap().unwrap();
    assert_eq!(old.state().category(), Category::Done);
    assert_eq!(old.completed_at().as_deref(), Some("2026-09-03T10:00:00Z"));
    // The next issue of the project comes after the repository's.
    let n = s
        .create_ticket(
            p.id(),
            &NewTicket::default().with_title("New".into()),
            &Actor::of(&matus),
        )
        .unwrap();
    assert_eq!(*n.key(), "LOS-14");
    // Pull requests stay pull requests.
    assert!(s.ticket("LOS", 14).unwrap().unwrap().repo().is_none());
    assert!(s.issue(repo.id(), 14).unwrap().unwrap().is_pull());
}
