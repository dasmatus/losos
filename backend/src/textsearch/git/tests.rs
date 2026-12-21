use super::*;

fn sh(dir: &Path, args: &[&str]) {
    let ok = Command::new("git")
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "-c",
            "init.defaultBranch=main",
        ])
        .args(args)
        .current_dir(dir)
        .status()
        .unwrap()
        .success();
    assert!(ok, "git {args:?}");
}

fn terms(q: &str) -> Vec<String> {
    crate::textsearch::terms(q)
}

#[test]
fn parses_grep_output() {
    let out = b"HEAD:a b.txt\x001\x00hello Tax\nHEAD:d/x:y.md\x0012\x00tax rate\n";
    assert_eq!(
        parse(out),
        [
            ("a b.txt".to_string(), 1, "hello Tax".to_string()),
            ("d/x:y.md".to_string(), 12, "tax rate".to_string()),
        ]
    );
    assert_eq!(
        parse(b"garbage"),
        [] as [(std::string::String, u64, std::string::String); 0]
    );
}

#[test]
fn searches_the_default_branch_of_each_repository() {
    let dir = assert_fs::TempDir::new().unwrap();
    let work = dir.path().join("work");
    std::fs::create_dir_all(work.join("src")).unwrap();
    sh(dir.path(), &["init", "-q", "work"]);
    std::fs::write(
        work.join("src/lib.rs"),
        "fn tax_rate() {}\n// TAX notes\nother\n",
    )
    .unwrap();
    std::fs::write(work.join("README.md"), "Nothing here\n").unwrap();
    sh(&work, &["add", "."]);
    sh(&work, &["commit", "-qm", "first"]);

    let root = dir.path().join("repositories");
    std::fs::create_dir_all(root.join("matus")).unwrap();
    sh(
        dir.path(),
        &[
            "clone",
            "-q",
            "--bare",
            "work",
            "repositories/matus/books.git",
        ],
    );
    sh(
        dir.path(),
        &[
            "clone",
            "-q",
            "--bare",
            "work",
            "repositories/matus/books.wiki.git",
        ],
    );
    sh(
        dir.path(),
        &["init", "-q", "--bare", "repositories/matus/empty.git"],
    );

    let found = search(
        &root,
        Path::new("git"),
        &terms("tax"),
        10,
        Instant::now() + Duration::from_secs(10),
    );
    assert_eq!(found.len(), 2, "{found:?}");
    assert!(found
        .iter()
        .all(|h| h.owner == "matus" && h.repo == "books" && h.branch == "main"));
    assert_eq!(found[0].path, "src/lib.rs");
    assert_eq!(found[0].line, 1);
    assert_eq!(found[0].snippet, ["fn ", "tax", "_rate() {}"]);

    let both = search(
        &root,
        Path::new("git"),
        &terms("tax notes"),
        10,
        Instant::now() + Duration::from_secs(10),
    );
    assert_eq!(both.len(), 1);
    assert_eq!(both[0].line, 2);

    let one = search(
        &root,
        Path::new("git"),
        &terms("tax"),
        1,
        Instant::now() + Duration::from_secs(10),
    );
    assert_eq!(one.len(), 1);
}
