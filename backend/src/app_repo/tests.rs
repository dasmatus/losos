use super::*;

fn app() -> UserApp {
    UserApp {
        id: "u1".into(),
        name: "Chores".into(),
        summary: Some("Who does what this week.".into()),
        prompt: Some("a chore list\nfor the kids".into()),
        source: "function App() { return <p>hi</p>; }".into(),
        code: String::new(),
        created_at: 1,
        updated_at: 1,
        repo: None,
    }
}

#[test]
fn names_are_prefixed_slugs_made_unique() {
    assert_eq!(repo_name("Chores", &[]), "app-chores");
    assert_eq!(
        repo_name("  Kids' chores!! 2026 ", &[]),
        "app-kids-chores-2026"
    );
    assert_eq!(repo_name("Účty a dane", &[]), "app-ucty-a-dane");
    assert_eq!(repo_name("Größe", &[]), "app-grose");
    assert_eq!(repo_name("😀", &[]), "app");
    let taken = vec!["app-chores".to_string(), "APP-CHORES-2".to_string()];
    assert_eq!(repo_name("Chores", &taken), "app-chores-3");
    let long = "a".repeat(100);
    assert_eq!(repo_name(&long, &[]).len(), "app-".len() + MAX_NAME_CHARS);
}

#[test]
fn a_version_is_its_source_and_name_and_reads_back() {
    let a = app();
    let f = first_files(&a);
    let names: Vec<_> = f.iter().map(|(n, _)| *n).collect();
    assert_eq!(names, vec![README_FILE, SOURCE_FILE, META_FILE]);
    assert!(f[0].1.starts_with("# Chores\n"));
    assert_eq!(
        files(&a).len(),
        2,
        "only the first version writes the README"
    );
    assert_eq!(f[1].1, a.source, "the source goes in as the app has it");
    let back = read_pushed(&a, Some(f[1].1.clone()), Some(f[2].1.clone())).unwrap();
    assert_eq!(back.name, "Chores");
    assert_eq!(back.summary.as_deref(), Some("Who does what this week."));
    assert_eq!(back.prompt.as_deref(), Some("a chore list\nfor the kids"));
    assert_eq!(back.source, a.source);
}

#[test]
fn a_pushed_version_needs_its_source_and_a_readable_meta() {
    let a = app();
    assert!(read_pushed(&a, None, None).unwrap_err().contains("app.jsx"));
    assert!(read_pushed(&a, Some("x".into()), Some("{".into()))
        .unwrap_err()
        .contains("losos-app.json"));
    let kept = read_pushed(&a, Some("x".into()), None).unwrap();
    assert_eq!(kept.name, "Chores");
    let renamed = read_pushed(&a, Some("x".into()), Some(r#"{"name":"Jobs"}"#.into())).unwrap();
    assert_eq!(renamed.name, "Jobs");
    assert_eq!(renamed.summary, None);
}

#[test]
fn messages_name_the_app_and_quote_the_request_once() {
    let a = app();
    let (s, b) = save_message(&a, true, &[]);
    assert_eq!(s, "Make Chores");
    assert!(b.contains("> a chore list\n> for the kids"));
    let (s, b) = save_message(&a, false, &["`x` is never made".to_string()]);
    assert_eq!(s, "Change Chores");
    assert!(!b.contains("asked for"));
    assert!(b.contains("- `x` is never made"));
    let (s, b) = refused_message(&a, "0123456789abcdef", "the app does not compile.");
    assert_eq!(s, "Keep Chores as it was");
    assert_eq!(b, "The box did not take 0123456: the app does not compile.");
    assert_eq!(sync_message(&a, false).0, "Keep Chores as the box has it");
}

#[test]
fn the_plan_follows_the_heads() {
    assert_eq!(plan("a", None, false, false), Plan::Push);
    assert_eq!(plan("a", Some("a"), false, false), Plan::Nothing);
    assert_eq!(plan("a", Some("b"), true, false), Plan::Take("b".into()));
    assert_eq!(plan("b", Some("a"), false, true), Plan::Push);
    assert_eq!(plan("b", Some("c"), false, false), Plan::Diverged);
}

#[test]
fn the_state_links_the_page() {
    let s = RepoState::new(Some("notshared/app-chores".into()), "synced", "");
    assert_eq!(s.view()["url"], "/repos/notshared/app-chores");
    assert_eq!(
        RepoState::new(None, "local", "x").view()["url"],
        Value::Null
    );
}
