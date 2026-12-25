use super::*;

#[test]
fn both_sides_moving_is_reported_and_nothing_touched() {
    let mut l = with_git(&["app-notes"]);
    cmd_put(&mut l, &draft("Notes", notes_source())).unwrap();
    cmd_sync(&mut l).unwrap();
    let pushed = l.push_from_clone(repo_url(), &[("notes.md", "x".to_string())]);
    let mut next = draft(
        "Notes",
        "function App() { return <Page title=\"Mine\" />; }",
    );
    next.set_id(Some("u1".into()));
    cmd_put(&mut l, &next).unwrap();
    let out = cmd_sync(&mut l).unwrap();
    assert_eq!(out["apps"][0]["repo"]["state"], "diverged", "{out}");
    assert_eq!(l.app_remotes()[repo_url()], pushed);
    assert!(l.user_apps().apps[0].source.contains("Mine"));
}

#[test]
fn git_not_up_leaves_the_app_local_and_tries_again() {
    let mut l = with_git(&["app-notes"]);
    cmd_put(&mut l, &draft("Notes", notes_source())).unwrap();
    l.set_quirk(crate::fake::Quirk::AppRemoteDown, true);
    let out = cmd_sync(&mut l).unwrap();
    assert_eq!(out["apps"][0]["repo"]["state"], "local");
    assert_eq!(
        out["apps"][0]["repo"]["name"], "notshared/app-notes-2",
        "the name is kept"
    );
    assert!(out["apps"][0]["repo"]["detail"]
        .as_str()
        .unwrap()
        .contains("tries again"));
    l.set_quirk(crate::fake::Quirk::AppRemoteDown, false);
    let out = cmd_sync(&mut l).unwrap();
    assert_eq!(out["apps"][0]["repo"]["state"], "synced");
    assert_eq!(
        l.git_calls()
            .iter()
            .filter(|c| c.starts_with("adminRepoEnsure notshared/app-"))
            .count(),
        1,
        "the repository is made once"
    );
}

#[test]
fn an_app_from_before_its_repository_gets_its_first_commit_on_the_next_sync() {
    let mut l = FakeLosos::default();
    cmd_put(&mut l, &draft("Notes", notes_source())).unwrap();
    l.app_heads_mut().clear();
    cmd_sync(&mut l).unwrap();
    let head = &l.app_commits()[&l.app_heads()["u1"]];
    assert_eq!(*head.subject(), "Make Notes");
    assert!(head.files().contains_key("README.md"));
}
