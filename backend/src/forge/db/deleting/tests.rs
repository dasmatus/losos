use crate::forge::db::{Store, Visibility};
use crate::forge::tracker::adopt::adopt_repo_issues;
use crate::forge::tracker::store::{Actor, Mention, NewTicket, ProjectEdit};
use crate::forge::tracker::Patch;

/// A box with the repository `garden`, whose one issue is in its project.
struct Garden {
    store: Store,
    repo: i64,
    project: i64,
}

impl Garden {
    fn new() -> Garden {
        let store = Store::in_memory().unwrap();
        let eva = store.ensure_user("eva", "", "").unwrap();
        let repo = store
            .create_repo(eva.id(), "garden", "", Visibility::Private, "main", None)
            .unwrap()
            .id();
        store
            .conn()
            .execute(
                "INSERT INTO issues (repo_id, number, poster_id, title, created, updated)
                 VALUES (?1, 1, ?2, 'Slugs', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
                [repo, eva.id()],
            )
            .unwrap();
        assert_eq!(adopt_repo_issues(&store).unwrap(), 1);
        let project = store.project_of_repo(repo).unwrap().unwrap().id();
        Garden {
            store,
            repo,
            project,
        }
    }

    /// An issue without a number of the repository, linked to pull request
    /// `pull`.
    fn add(&self, new: &NewTicket, pull: &str) {
        let eva = Actor::new(None, "eva".into());
        let made = self.store.create_ticket(self.project, new, &eva).unwrap();
        let link = Mention::build()
            .kind("pull")
            .target(pull)
            .title("")
            .closes(true);
        self.store
            .add_link(made.id(), self.repo, &link.done(), &eva)
            .unwrap();
    }

    /// Whether the project outlives the repository.
    fn project_stays(&self) -> bool {
        self.store.delete_repo(self.repo).unwrap();
        assert!(self.store.repo_by_id(self.repo).unwrap().is_none());
        self.store.project_by_id(self.project).unwrap().is_some()
    }
}

#[test]
fn a_project_with_only_the_repositorys_issues_goes_with_it() {
    let garden = Garden::new();
    assert!(!garden.project_stays());
    assert!(garden.store.ticket("GAR", 1).unwrap().is_none());
}

#[test]
fn an_issue_made_for_a_pull_request_goes_too() {
    let garden = Garden::new();
    garden.add(&NewTicket::for_pull(3, "Plant earlier", None), "3");
    assert!(!garden.project_stays());
}

#[test]
fn a_project_with_an_issue_of_its_own_stays() {
    let garden = Garden::new();
    let new = NewTicket::default().with_title("Order seeds".into());
    garden.add(&new, "3");
    assert!(garden.project_stays());
}

#[test]
fn a_project_somebody_named_stays() {
    let garden = Garden::new();
    let named = ProjectEdit::build()
        .name(Some("Spring"))
        .description(None)
        .color(None)
        .visibility(None)
        .lead(Patch::Keep)
        .archived(None)
        .done();
    garden.store.update_project(garden.project, named).unwrap();
    assert!(garden.project_stays());
}
