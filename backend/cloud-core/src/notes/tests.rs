use super::*;
use alloc::vec::Vec;

#[test]
fn a_name_says_what_is_read() {
    assert_eq!(NoteKind::of("Plan.NOTE"), Some(NoteKind::Markdown));
    assert_eq!(NoteKind::of("Plan.md"), Some(NoteKind::Markdown));
    assert_eq!(NoteKind::of("Map.canvas"), Some(NoteKind::Canvas));
    assert_eq!(NoteKind::of(".md"), None);
    assert_eq!(NoteKind::of("č.m"), None);
    assert!(NoteKind::is_read(2 << 20) && !NoteKind::is_read((2 << 20) + 1));
}

#[test]
fn paths_are_the_vaults_own_and_dot_folders_are_hidden() {
    let vault = Vault::at("Work/Vault", "Vault", 7);
    let relative = |path| vault.relative(path);
    assert_eq!(relative("Work/Vault/Sub/a.md").as_deref(), Some("Sub/a.md"));
    assert_eq!(relative("Work/Vault"), None);
    assert_eq!(relative("Work/Vault/.trash/a.md"), None);
    let home = Vault::at("", "home", 1);
    assert_eq!(
        (home.name().as_str(), home.relative("a.md")),
        ("", Some("a.md".into()))
    );
}

#[test]
fn a_note_named_for_the_words_comes_first() {
    let mut search = Search::of("Garden plan").unwrap();
    search.read("Log.md", "The garden plan is late\nplan\nGarden PLAN again");
    search.read("Garden plan.md", "nothing here");
    search.read("Other.md", "garden");
    let hits = search.best();
    let got: Vec<(&str, usize)> = hits.iter().map(|h| (h.path().as_str(), h.line())).collect();
    assert_eq!(got, [("Garden plan.md", 0), ("Log.md", 0), ("Log.md", 2)]);
    assert!(Search::of("  ").is_none());
}
