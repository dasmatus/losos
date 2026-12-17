use super::super::db::Visibility;
use super::*;

mod fixture;
use fixture::fixture;

#[test]
fn forgejo_records_land_and_every_gap_is_named() {
    let (state, from) = fixture();
    let store = Store::in_memory().unwrap();
    let r = import(&store, state.path(), from.path()).unwrap();
    let (matus_id, notes) = accounts_land(&store, state.path());
    let one_id = issues_land(&store, state.path(), &notes);
    gaps_are_named(&r);

    // Again: nothing doubles.
    let again = import(&store, state.path(), from.path()).unwrap();
    assert_eq!(again.imported["issue"], 2);
    assert_eq!(
        store
            .issues(
                notes.id,
                super::super::db::IssueFilter {
                    closed: None,
                    pulls: None
                }
            )
            .unwrap()
            .len(),
        2
    );
    assert_eq!(store.comments(one_id).unwrap().len(), 1);
    assert_eq!(store.tokens(matus_id).unwrap().len(), 1);
}

/// Accounts, repositories, collaborators and tokens.
fn accounts_land(store: &Store, state: &Path) -> (i64, super::super::db::Repo) {
    let matus = store.user("matus").unwrap().unwrap();
    assert!(matus.is_admin && matus.full_name == "Matus K");
    assert!(
        store.user("team").unwrap().is_some(),
        "an organisation is an account"
    );
    assert!(store.user("forgejo-actions").unwrap().is_none());

    let notes = store.repo("matus", "notes").unwrap().unwrap();
    assert!(notes.private && notes.description == "My notes");
    assert_eq!(notes.visibility, Visibility::Private);
    let hooks = state.join("repositories/matus/notes.git/hooks");
    let left: Vec<_> = std::fs::read_dir(&hooks)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    assert_eq!(left, vec!["update.sample"], "Forgejo's hooks are gone");
    let site = store.repo("team", "site").unwrap().unwrap();
    assert_eq!(site.default_branch, "trunk");
    // Public under an organisation only signed-in people could see.
    assert_eq!(site.visibility, Visibility::Internal);
    assert!(
        store.repo("matus", "gone").unwrap().is_none(),
        "no Git data, no record"
    );
    let eva = store.user("eva").unwrap().unwrap();
    assert_eq!(
        store.collaborator(notes.id, eva.id).unwrap(),
        super::super::db::Permission::Read
    );
    assert_eq!(
        store.collaborator(site.id, eva.id).unwrap(),
        super::super::db::Permission::Write
    );

    // The old token opens LosOS Repos; the package-only one does not exist.
    let (who, t) = store
        .token_owner("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa1234abcd")
        .unwrap()
        .unwrap();
    assert_eq!(who.login, "Matus");
    assert_eq!(t.scopes, vec!["read:user", "write:repository"]);
    assert_eq!(store.tokens(matus.id).unwrap().len(), 1);
    (matus.id, notes)
}

/// Issues, pull requests, comments and attachments.
fn issues_land(store: &Store, state: &Path, notes: &super::super::db::Repo) -> i64 {
    let issues = store
        .issues(
            notes.id,
            super::super::db::IssueFilter {
                closed: None,
                pulls: None,
            },
        )
        .unwrap();
    assert_eq!(issues.len(), 2);
    let one = store.issue(notes.id, 1).unwrap().unwrap();
    assert_eq!(one.title, "Fix the backup script");
    assert_eq!(one.poster, "Matus");
    assert_eq!(one.labels[0].name, "bug");
    assert_eq!(one.assignees, vec!["eva"]);
    let two = store.issue(notes.id, 2).unwrap().unwrap();
    assert!(two.is_pull && two.closed && two.merged);
    assert_eq!(two.poster, "old-eva", "a gone account keeps its name");
    assert_eq!(
        (two.head_branch.as_deref(), two.base_branch.as_deref()),
        (Some("fast"), Some("main"))
    );
    assert_eq!(store.comments(one.id).unwrap()[0].body, "Seen it too.");
    assert!(store.comments(two.id).unwrap()[0]
        .body
        .starts_with("On `backup.sh` line 12:"));
    let att = store.attachments(one.id).unwrap();
    assert_eq!(att[0].name, "log.txt");
    assert_eq!(
        std::fs::read_to_string(state.join("attachments").join(&att[0].uuid)).unwrap(),
        "hello"
    );
    one.id
}

/// Everything not carried over is named in the report.
fn gaps_are_named(r: &Report) {
    let notes_text = r.not_imported.join("\n");
    for expected in [
        "forgejo-actions",
        "\"Matus/gone\" had no Git data",
        "\"packages\" only allowed",
        "1 timeline entries",
        "release file \"v1.tar.gz\"",
        "1 milestones",
        "organisation \"team\"",
    ] {
        assert!(
            notes_text.contains(expected),
            "{expected} not in:\n{notes_text}"
        );
    }
    assert_eq!(r.forgejo["issue"], 2);
    assert_eq!(r.imported["issue"], 2);
}

#[test]
fn forgejo_scopes_keep_what_losos_repos_has() {
    assert_eq!(scopes("all"), vec!["all"]);
    assert_eq!(
        scopes("read:package,write:issue,read:repository"),
        vec!["read:repository", "write:issue"]
    );
    assert!(scopes("public-only,read:notification").is_empty());
}
