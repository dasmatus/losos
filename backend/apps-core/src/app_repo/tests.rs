//! An app's repository, from its name to where it stands.

use super::*;
use alloc::{string::ToString, vec, vec::Vec};
use serde_json::Value;

fn app() -> Version<'static> {
    Version::build()
        .name("Chores")
        .summary(Some("Who does what this week."))
        .prompt(Some("a chore list\nfor the kids"))
        .source("function App() { return <p>hi</p>; }")
        .done()
}

#[test]
fn names_are_prefixed_slugs_made_unique() {
    assert_eq!(RepoName::of("Chores", &[]), "app-chores");
    assert_eq!(
        RepoName::of("  Kids' chores!! 2026 ", &[]),
        "app-kids-chores-2026"
    );
    assert_eq!(RepoName::of("Účty a dane", &[]), "app-ucty-a-dane");
    assert_eq!(RepoName::of("Größe", &[]), "app-grose");
    assert_eq!(RepoName::of("😀", &[]), "app");
    let taken = vec!["app-chores".to_string(), "APP-CHORES-2".to_string()];
    assert_eq!(RepoName::of("Chores", &taken), "app-chores-3");
    let long = "a".repeat(100);
    assert_eq!(
        RepoName::of(&long, &[]).len(),
        "app-".len() + repo_name::Limit::Letters.most()
    );
}

#[test]
fn a_version_is_its_source_and_name_and_reads_back() {
    let chores = app();
    let files = chores.first_files();
    let names: Vec<_> = files.iter().map(|(name, _)| *name).collect();
    assert_eq!(names, vec!["README.md", "app.jsx", "losos-app.json"]);
    assert!(files[0].1.starts_with("# Chores\n"));
    assert_eq!(
        chores.files().len(),
        2,
        "only the first version writes the README"
    );
    assert_eq!(
        files[1].1,
        chores.source(),
        "the source goes in as the app has it"
    );
    assert_eq!(
        files[2].1,
        "{\n  \"name\": \"Chores\",\n  \"summary\": \"Who does what this week.\",\n  \
         \"prompt\": \"a chore list\\nfor the kids\"\n}\n"
    );
    let back = Pushed::read(&chores, Some(files[1].1.clone()), Some(files[2].1.clone())).unwrap();
    assert_eq!(*back.name(), "Chores");
    assert_eq!(back.summary().as_deref(), Some("Who does what this week."));
    assert_eq!(back.prompt().as_deref(), Some("a chore list\nfor the kids"));
    assert_eq!(*back.source(), chores.source());
}

#[test]
fn a_pushed_version_needs_its_source_and_a_readable_meta() {
    let chores = app();
    assert!(Pushed::read(&chores, None, None)
        .unwrap_err()
        .contains("app.jsx"));
    assert!(Pushed::read(&chores, Some("x".into()), Some("{".into()))
        .unwrap_err()
        .contains("losos-app.json"));
    let kept = Pushed::read(&chores, Some("x".into()), None).unwrap();
    assert_eq!(*kept.name(), "Chores");
    let renamed =
        Pushed::read(&chores, Some("x".into()), Some(r#"{"name":"Jobs"}"#.into())).unwrap();
    assert_eq!(*renamed.name(), "Jobs");
    assert_eq!(*renamed.summary(), None);
}

#[test]
fn messages_name_the_app_and_quote_the_request_once() {
    let chores = app();
    let (subject, body) = chores.save_message(true, &[]);
    assert_eq!(subject, "Make Chores");
    assert!(body.contains("> a chore list\n> for the kids"));
    let (subject, body) = chores.save_message(false, &["`x` is never made".to_string()]);
    assert_eq!(subject, "Change Chores");
    assert!(!body.contains("asked for"));
    assert!(body.contains("- `x` is never made"));
    let (subject, body) = chores.refused_message("0123456789abcdef", "the app does not compile.");
    assert_eq!(subject, "Keep Chores as it was");
    assert_eq!(
        body,
        "The box did not take 0123456: the app does not compile."
    );
    assert_eq!(
        chores.sync_message(false).0,
        "Keep Chores as the box has it"
    );
}

#[test]
fn the_plan_follows_the_heads() {
    assert_eq!(Plan::of("a", None, false, false), Plan::Push);
    assert_eq!(Plan::of("a", Some("a"), false, false), Plan::Nothing);
    assert_eq!(
        Plan::of("a", Some("b"), true, false),
        Plan::Take("b".into())
    );
    assert_eq!(Plan::of("b", Some("a"), false, true), Plan::Push);
    assert_eq!(Plan::of("b", Some("c"), false, false), Plan::Diverged);
}

#[test]
fn the_state_links_the_page() {
    let state = RepoState::new(
        Some("notshared/app-chores".into()),
        losos_states::State::Synced,
        "",
    );
    assert_eq!(state.view()["url"], "/repos/notshared/app-chores");
    assert_eq!(
        RepoState::new(None, losos_states::State::Local, "x").view()["url"],
        Value::Null
    );
}
