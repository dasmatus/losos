use super::*;

#[test]
fn a_new_repository_takes_a_readme_commit() {
    let dir = std::env::temp_dir().join(format!("losos-repos-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let git = Git::new("git", &dir);
    let repo = dir.join("o/r.git");
    git.init_bare(&repo, "main").unwrap();
    assert_eq!(git.refs(&repo).unwrap().len(), 0);
    let who = Signature {
        name: "Jana".into(),
        email: "jana@localhost".into(),
    };
    let sha = git.initial_commit(&repo, "main", "# r\n", &who).unwrap();
    let refs = git.refs(&repo).unwrap();
    assert_eq!(
        refs,
        vec![Ref {
            name: "refs/heads/main".into(),
            sha: sha.clone(),
        }]
    );
    assert_eq!(
        git.run(&repo, &["show", "main:README.md"]).unwrap(),
        "# r\n"
    );
    std::fs::remove_dir_all(&dir).unwrap();
}
#[test]
fn a_wiki_is_written_file_by_file() {
    let dir = std::env::temp_dir().join(format!("losos-wiki-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let git = Git::new("git", &dir);
    let repo = dir.join("o/r.wiki.git");
    git.init_bare(&repo, "main").unwrap();
    let who = Signature {
        name: "Jana".into(),
        email: "jana@localhost".into(),
    };
    let save = |parent: Option<&str>, path: &str, bytes: Option<&[u8]>, message: &str| {
        let change = FileChange {
            path,
            bytes,
            message,
        };
        git.write_file(&repo, "main", parent, &change, &who)
    };
    let first = save(
        None,
        "Home.md",
        Some(b"# Home\nWater the beans.\n"),
        "Add Home",
    )
    .unwrap();
    let second = save(
        Some(&first),
        "Guides/Setup.md",
        Some(b"Set up the hose.\n"),
        "Add Setup",
    )
    .unwrap();
    let files: Vec<String> = git
        .files(&repo, &second)
        .unwrap()
        .into_iter()
        .map(|f| f.0)
        .collect();
    assert_eq!(files, ["Guides/Setup.md", "Home.md"]);
    // A save that started from the first commit cannot land over the second.
    assert!(save(Some(&first), "Home.md", Some(b"mine"), "Update Home").is_err());
    assert_eq!(
        git.commit_of(&repo, "main").unwrap().as_deref(),
        Some(second.as_str())
    );
    // Nor can a first save once there is a page.
    assert!(save(None, "Other.md", Some(b"x"), "Add Other").is_err());
    let hits = git.grep(&repo, &second, "WATER", "*.md", 3).unwrap();
    assert_eq!(
        hits,
        vec![("Home.md".to_string(), 2, "Water the beans.".to_string())]
    );
    assert_eq!(
        git.grep(&repo, &second, "nothing like it", "*.md", 3)
            .unwrap()
            .len(),
        0
    );
    let third = save(Some(&second), "Home.md", None, "Delete Home").unwrap();
    let files: Vec<String> = git
        .files(&repo, &third)
        .unwrap()
        .into_iter()
        .map(|f| f.0)
        .collect();
    assert_eq!(files, ["Guides/Setup.md"]);
    let changes: Vec<String> = git
        .changes(&repo, &third, "Home.md", 10)
        .unwrap()
        .into_iter()
        .map(|c| c.subject)
        .collect();
    assert_eq!(changes, ["Delete Home", "Add Home"]);
    std::fs::remove_dir_all(&dir).unwrap();
}
