use super::CodeOwners;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// Whether a file with this one pattern gives `path` to Eva.
fn covers(pattern: &str, path: &str) -> bool {
    CodeOwners::parse(&format!("{pattern} @eva")).of(path) == ["eva"]
}

fn paths(names: &[&str]) -> Vec<String> {
    names.iter().map(ToString::to_string).collect()
}

#[test]
fn a_pattern_covers_what_github_says_it_does() {
    for (pattern, path) in [
        ("*", "deep/down/file.rs"),
        ("*.js", "web/src/app.js"),
        ("/build/logs/", "build/logs/today/one.log"),
        ("docs/*", "docs/start.md"),
        ("apps/", "web/apps/one/main.rs"),
        ("/docs/", "docs/a/b.md"),
        ("/scripts", "scripts/deep/run.sh"),
        ("**/logs", "build/logs/one.log"),
        ("docs/**", "docs/a/b.md"),
        ("/a/**/z.md", "a/z.md"),
        ("/a/**/z.md", "a/b/c/z.md"),
        ("read?e.md", "README.md".to_lowercase().as_str()),
        ("two\\ words.md", "two words.md"),
    ] {
        assert!(covers(pattern, path), "{pattern} covers {path}");
    }
    for (pattern, path) in [
        ("*.js", "web/app.jsx"),
        ("/build/logs/", "old/build/logs/one.log"),
        ("docs/*", "docs/build/start.md"),
        ("apps/", "apps"),
        ("/docs/", "web/docs/a.md"),
        ("/scripts", "old/scripts/run.sh"),
        ("!*.js", "app.js"),
        ("[ab].js", "a.js"),
    ] {
        assert!(!covers(pattern, path), "{pattern} leaves {path}");
    }
}

#[test]
fn the_last_rule_that_matches_counts() {
    let owners = CodeOwners::parse(
        "# Who reads what\n\n* @matus\n/web/ @eva @Jana # the pages\n/web/old/\n/api/ @org/team a@b.sk\n",
    );
    assert_eq!(owners.of("README.md"), ["matus"]);
    assert_eq!(owners.of("web/app.js"), ["eva", "Jana"]);
    assert_eq!(owners.of("web/old/app.js"), [""; 0]);
    assert!(owners.of("api/main.rs").is_empty(), "no team, no address");
    assert_eq!(
        owners.of_all(&paths(&["web/a.js", "README.md", "web/b.js"])),
        ["eva", "Jana", "matus"]
    );
}

#[test]
fn an_owner_of_all_the_files_owns_the_change() {
    let owners = CodeOwners::parse("/web/ @eva @Jana\n/docs/ @eva\n");
    let both = paths(&["web/a.js", "docs/a.md"]);
    assert!(owners.owns_all("eva", "matus", &both));
    assert!(!owners.owns_all("jana", "matus", &both));
    assert!(owners.owns_all("jana", "matus", &paths(&["web/a.js"])));
    assert!(
        !owners.owns_all("matus", "matus", &both),
        "Eva answers here"
    );
}

#[test]
fn what_nobody_is_named_for_is_the_repository_owners() {
    let none = CodeOwners::default();
    for list in [paths(&["a.md"]), Vec::new()] {
        assert!(none.owns_all("matus", "Matus", &list));
        assert!(!none.owns_all("eva", "matus", &list));
    }
}

#[test]
fn many_stars_take_no_longer() {
    let pattern = format!("{}b", "*a".repeat(2_000));
    assert!(!covers(&pattern, &"a".repeat(20_000)));
}
