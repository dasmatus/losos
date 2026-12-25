use super::*;

fn head_files(l: &FakeLosos, id: &str) -> std::collections::BTreeMap<String, String> {
    let head = &l.app_heads()[id];
    l.app_commits()[head].files().clone()
}

#[test]
fn every_save_is_a_commit_and_the_first_one_has_the_readme() {
    let mut l = FakeLosos::default();
    cmd_put(&mut l, &draft("Notes", notes_source())).unwrap();
    let first = l.app_heads()["u1"].clone();
    let c = &l.app_commits()[&first];
    assert_eq!(*c.subject(), "Make Notes");
    assert!(c.body().contains("> a notes app"), "{}", c.body());
    assert_eq!(c.files()["app.jsx"], notes_source());
    assert!(c.files()["README.md"].starts_with("# Notes"));
    let mut next = draft(
        "Notes",
        "function App() { return <Page title=\"Notes\" />; }",
    );
    next.set_id(Some("u1".into()));
    cmd_put(&mut l, &next).unwrap();
    let second = &l.app_commits()[&l.app_heads()["u1"]];
    assert_eq!(*second.subject(), "Change Notes");
    assert_eq!(second.parent().as_deref(), Some(first.as_str()));
    assert!(
        second.files().contains_key("README.md"),
        "the README is kept"
    );
    // Saving the same thing again makes no commit.
    cmd_put(&mut l, &next).unwrap();
    assert_eq!(l.app_commits().len(), 2);
    cmd_delete(&mut l, "u1").unwrap();
    assert!(!l.app_heads().contains_key("u1"));
}

#[test]
fn with_git_off_the_versions_stay_on_the_box() {
    let mut l = FakeLosos::default();
    cmd_put(&mut l, &draft("Notes", notes_source())).unwrap();
    let out = cmd_sync(&mut l).unwrap();
    assert_eq!(out["apps"][0]["repo"]["state"], "local");
    assert_eq!(out["apps"][0]["repo"]["url"], Value::Null);
    assert_eq!(*l.app_pushes(), [] as [std::string::String; 0]);
    assert_eq!(*l.git_calls(), [] as [std::string::String; 0]);
}

#[test]
fn a_saved_app_gets_a_private_repository_with_a_free_name_and_is_pushed() {
    let mut l = with_git(&["losos-config", "app-notes"]);
    cmd_put(&mut l, &draft("Notes", notes_source())).unwrap();
    let out = cmd_sync(&mut l).unwrap();
    assert_eq!(out["apps"][0]["repo"]["state"], "synced", "{out}");
    assert_eq!(out["apps"][0]["repo"]["name"], "notshared/app-notes-2");
    assert_eq!(
        out["apps"][0]["repo"]["url"],
        "/repos/notshared/app-notes-2"
    );
    assert!(l
        .git_calls()
        .contains(&"adminRepoEnsure notshared/app-notes-2".to_string()));
    assert_eq!(l.app_remotes()[repo_url()], l.app_heads()["u1"]);
    // Kept: the next sync neither lists nor makes anything, nor pushes.
    let calls = l.git_calls().len();
    let out = cmd_sync(&mut l).unwrap();
    assert_eq!(l.git_calls().len(), calls);
    assert_eq!(l.app_pushes().len(), 1);
    assert_eq!(out["apps"][0]["repo"]["state"], "synced");
}

#[test]
fn a_pushed_version_that_passes_the_checks_becomes_the_app() {
    let mut l = with_git(&["app-notes"]);
    cmd_put(&mut l, &draft("Notes", notes_source())).unwrap();
    cmd_sync(&mut l).unwrap();
    let new_source = "function App() { return <Page title=\"Shopping\" />; }";
    let meta = r#"{"name": "Shopping", "summary": "What to buy."}"#;
    let pushed = l.push_from_clone(
        repo_url(),
        &[
            ("app.jsx", new_source.to_string()),
            ("losos-app.json", meta.to_string()),
            ("notes.md", "mine".to_string()),
        ],
    );
    let out = cmd_sync(&mut l).unwrap();
    assert_eq!(out["apps"][0]["repo"]["state"], "synced", "{out}");
    let app = &l.user_apps().apps[0];
    assert_eq!(app.name, "Shopping");
    assert_eq!(app.summary.as_deref(), Some("What to buy."));
    assert_eq!(app.source, new_source);
    assert!(app.code.contains("Shopping"));
    // The box rewrote losos-app.json its own way, on top of the push,
    // and kept the owner's own file.
    let head = l.app_heads()["u1"].clone();
    assert_eq!(
        l.app_commits()[&head].parent().as_deref(),
        Some(pushed.as_str())
    );
    assert_eq!(
        *l.app_commits()[&head].subject(),
        "Keep Shopping as the box has it"
    );
    assert_eq!(head_files(&l, "u1")["notes.md"], "mine");
    assert_eq!(l.app_remotes()[repo_url()], head);
    // The data is the app's still.
    assert!(cmd_data(&mut l, "u1").unwrap().is_some());
}

#[test]
fn a_pushed_version_that_does_not_compile_is_answered_and_the_app_kept() {
    let mut l = with_git(&["app-notes"]);
    cmd_put(&mut l, &draft("Notes", notes_source())).unwrap();
    cmd_sync(&mut l).unwrap();
    let pushed = l.push_from_clone(
        repo_url(),
        &[("app.jsx", "function App() { return <p>; }".to_string())],
    );
    let out = cmd_sync(&mut l).unwrap();
    assert_eq!(out["apps"][0]["repo"]["state"], "refused", "{out}");
    let detail = out["apps"][0]["repo"]["detail"].as_str().unwrap();
    assert!(
        detail.contains(&pushed[..7]) && detail.contains("does not compile"),
        "{detail}"
    );
    assert_eq!(
        l.user_apps().apps[0].source,
        notes_source(),
        "the app is kept as it was"
    );
    let head = l.app_heads()["u1"].clone();
    let answer = &l.app_commits()[&head];
    assert_eq!(*answer.subject(), "Keep Notes as it was");
    assert_eq!(
        answer.parent().as_deref(),
        Some(pushed.as_str()),
        "one line of history"
    );
    assert_eq!(answer.files()["app.jsx"], notes_source());
    assert_eq!(l.app_remotes()[repo_url()], head, "the answer is pushed");
    // The refusal stays on the page until a new version lands.
    let out = cmd_sync(&mut l).unwrap();
    assert_eq!(out["apps"][0]["repo"]["state"], "refused");
    let mut next = draft(
        "Notes",
        "function App() { return <Page title=\"Notes 2\" />; }",
    );
    next.set_id(Some("u1".into()));
    cmd_put(&mut l, &next).unwrap();
    let out = cmd_sync(&mut l).unwrap();
    assert_eq!(out["apps"][0]["repo"]["state"], "synced");
}
