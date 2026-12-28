use super::*;
use crate::fake::FakeLosos;
#[cfg(test)]
mod data_ops;

mod saving;
mod syncing;
mod versions;

fn notes_source() -> &'static str {
    "function App() { const notes = useCollection('notes'); return <Page title=\"Notes\">{notes.items.length}</Page>; }"
}

fn draft(name: &str, source: &str) -> Draft {
    Draft::build()
        .id(None)
        .name(name.into())
        .summary(Some("Notes.".into()))
        .prompt(Some("a notes app".into()))
        .source(source.into())
        .done()
}

/// A fake LosOS Repos that has the owner, lists `existing` as theirs and
/// makes any app repository asked for.
fn with_git(existing: &[&str]) -> FakeLosos {
    let mut l = FakeLosos::default().with_config_repo();
    let repos: Vec<Value> = existing.iter().map(|n| json!({ "name": n })).collect();
    l.git_routes_mut().insert(
        "accountRepos notshared".to_string(),
        (200, Value::Array(repos).to_string()),
    );
    for name in ["app-notes", "app-notes-2", "app-chores"] {
        l.git_routes_mut().insert(
            format!("adminRepoEnsure notshared/{name}"),
            (201, format!(r#"{{"name": "{name}"}}"#)),
        );
    }
    l
}

fn repo_url() -> &'static str {
    "http://127.0.0.1:3000/notshared/app-notes-2.git"
}

fn message(e: &anyhow::Error) -> String {
    e.downcast_ref::<Invalid>()
        .expect("an Invalid")
        .reason()
        .clone()
}
