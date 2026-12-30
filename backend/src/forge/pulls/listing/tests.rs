use super::*;
use crate::forge::db::{IssueFilter, Permission, Repo, ReviewState, User, Visibility};
use crate::forge::gitcmd::{FileChange, Signature};
use crate::forge::statuses::{self, NewStatus};
use crate::forge::test_box::state_at;
use losos_db::params;
use losos_states::State as Word;

/// Eva's repository `notes` with pull requests stacked in it.
struct Shelf {
    state: State,
    repo: Repo,
    eva: User,
}

impl Shelf {
    fn at(dir: &std::path::Path) -> Shelf {
        let state = state_at(dir);
        let eva = state.store().ensure_user("eva", "", "").unwrap();
        let made = crate::forge::api::create_repo(
            &state,
            &eva,
            "notes",
            "",
            Visibility::Private,
            "main",
            true,
        );
        Shelf {
            repo: made.unwrap(),
            state,
            eva,
        }
    }

    fn pulls(&self) -> Pulls<'_> {
        Pulls::new(&self.state, &self.repo)
    }

    /// Opens one from a new commit on `head` into `base`.
    fn open(&self, head: &str, base: &str) -> (Issue, String) {
        let (git, dir) = (self.state.git(), self.pulls().dir());
        git.run(&dir, &["branch", head, base]).unwrap();
        let from = git.commit_of(&dir, head).unwrap();
        let change = FileChange::build()
            .path(head)
            .bytes(Some(b"x\n"))
            .message(head)
            .done();
        let who = Signature::new("Eva".into(), "eva@box.local".into());
        git.write_file(&dir, head, from.as_deref(), &change, &who)
            .unwrap();
        let store = self.state.store();
        let pull = store
            .create_issue(self.repo.id(), self.eva.id(), head, "", Some((head, base)))
            .unwrap();
        (pull, git.commit_of(&dir, head).unwrap().unwrap())
    }

    fn check(&self, commit: &str, context: &str, state: Word) {
        let status = NewStatus::build()
            .state(state)
            .context(context.to_string())
            .description(String::new())
            .target_url(String::new())
            .done();
        statuses::set(
            self.state.store(),
            self.repo.id(),
            commit,
            &status,
            "mesh-ci",
        )
        .unwrap();
    }

    fn listed(&self, closed: bool, caller: &Caller) -> Vec<Value> {
        let filter = IssueFilter::new(Some(closed), Some(true));
        self.pulls().listed(filter, caller).ok().unwrap()
    }
}

#[test]
fn a_row_has_its_checks_comments_review_and_place() {
    let tmp = tempfile::tempdir().unwrap();
    let shelf = Shelf::at(tmp.path());
    let store = shelf.state.store();
    let (low, commit) = shelf.open("beans", "main");
    let (top, _) = shelf.open("water", "beans");
    let (gone, old) = shelf.open("peas", "main");
    shelf.check(&commit, "test", Word::Success);
    shelf.check(&commit, "lint", Word::Cancelled);
    shelf.check(&old, "test", Word::Error);
    store
        .set_closed(gone.id(), true, Some((&old, &commit)))
        .unwrap();
    store.add_comment(low.id(), shelf.eva.id(), "Hi").unwrap();
    let bob = store.ensure_user("bob", "", "").unwrap();
    store
        .set_collaborator(shelf.repo.id(), bob.id(), Permission::Write)
        .unwrap();
    store.request_review(top.id(), bob.id(), None).unwrap();
    store
        .create_review(low.id(), bob.id(), ReviewState::Approved, "", &commit, &[])
        .unwrap();

    let rows = shelf.listed(false, &Caller::person(shelf.eva.clone()));
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[1]["number"], low.number());
    assert_eq!(
        rows[1]["overview"],
        json!({
            "checks": {
                "state": "cancelled", "total": 2, "success": 1, "failure": 0,
                "pending": 0, "cancelled": 1, "skipped": 0,
            },
            "comments": 1,
            "review": "approved",
            "linked_issues": 0,
            "stack": { "place": 1, "size": 2 },
        })
    );
    assert_eq!(rows[0]["overview"]["review"], "requested");
    assert_eq!(rows[0]["overview"]["checks"], Value::Null);
    let closed = shelf.listed(true, &Caller::nobody());
    assert_eq!(closed[0]["overview"]["checks"]["failure"], 1);
    assert_eq!(closed[0]["overview"]["linked_issues"], Value::Null);
    assert_eq!(closed[0]["overview"]["stack"], Value::Null);
    assert_eq!(store.pull_counts(shelf.repo.id()).unwrap(), (2, 1));
}

#[test]
fn labels_people_and_linked_issues_land_on_their_own_rows() {
    let tmp = tempfile::tempdir().unwrap();
    let shelf = Shelf::at(tmp.path());
    let store = shelf.state.store();
    let (one, _) = shelf.open("beans", "main");
    let (two, _) = shelf.open("peas", "main");
    let caller = Caller::person(shelf.eva.clone());
    let actor = crate::forge::tracker::store::Actor::of(&shelf.eva);
    crate::forge::tracker::pull_issue::PullIssue::build()
        .state(&shelf.state)
        .repo(&shelf.repo)
        .pull(&two)
        .caller(&caller)
        .actor(&actor)
        .done()
        .open()
        .unwrap()
        .unwrap();
    {
        let conn = store.conn();
        conn.execute(
            "INSERT INTO labels (id, repo_id, name) VALUES (1, ?1, 'soil'), (2, ?1, 'bug')",
            params![shelf.repo.id()],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO issue_labels (issue_id, label_id) VALUES (?1, 1), (?1, 2)",
            params![one.id()],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO issue_assignees (issue_id, user_id) VALUES (?1, ?2)",
            params![two.id(), shelf.eva.id()],
        )
        .unwrap();
    }
    let rows = shelf.listed(false, &Caller::person(shelf.eva.clone()));
    let row = |pull: &Issue| rows.iter().find(|row| row["number"] == pull.number());
    let (one, two) = (row(&one).unwrap(), row(&two).unwrap());
    assert_eq!(one["labels"][0]["name"], "bug");
    assert_eq!(one["labels"][1]["name"], "soil");
    assert_eq!(one["assignees"], json!([]));
    assert_eq!(one["overview"]["linked_issues"], 0);
    assert_eq!(two["labels"], json!([]));
    assert_eq!(two["assignees"], json!([{ "login": "eva" }]));
    assert_eq!(two["overview"]["linked_issues"], 1);
}

#[test]
fn checks_of_thousands_of_commits_are_one_question() {
    let tmp = tempfile::tempdir().unwrap();
    let shelf = Shelf::at(tmp.path());
    let commits: Vec<String> = (0..3000).map(|at| format!("{at:040x}")).collect();
    shelf.check(&commits[2999], "test", Word::Skipped);
    let asked: Vec<&str> = commits.iter().map(String::as_str).collect();
    let tallies = shelf.state.store().check_tallies(shelf.repo.id(), &asked);
    let tallies = tallies.unwrap();
    assert_eq!(tallies.len(), 1);
    assert_eq!(tallies[&commits[2999]].skipped(), 1);
}
