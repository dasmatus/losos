use super::*;

#[test]
fn paths_stay_inside_the_repository() {
    assert_eq!(
        RepoPath::clean("/src/main.rs/").as_deref(),
        Some("src/main.rs")
    );
    assert_eq!(RepoPath::clean("").as_deref(), Some(""));
    for bad in ["../etc/passwd", "a/../b", "a//b", "a/./b", "a\0b"] {
        assert!(RepoPath::clean(bad).is_none(), "{bad}");
    }
}

#[test]
fn a_readme_is_one_of_the_usual_names() {
    assert!(RepoPath::is_readme("README.md"));
    assert!(RepoPath::is_readme("readme"));
    assert!(!RepoPath::is_readme("README.rst"));
}
