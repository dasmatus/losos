//! Tests of `glob`.

use super::Glob;
use std::string::ToString;
use std::vec::Vec;

#[test]
fn github_examples() {
    assert!(Glob::matches("feature/*", "feature/my-branch"));
    assert!(!Glob::matches("feature/*", "feature/your/branch"));
    assert!(Glob::matches("feature/**", "feature/your/branch"));
    assert!(Glob::matches("main", "main"));
    assert!(!Glob::matches("main", "mainline"));
    assert!(Glob::matches("v2*", "v2.0.1"));
    assert!(Glob::matches("v[12].[0-9]+.[0-9]+", "v1.10.1"));
    assert!(!Glob::matches("v[12].[0-9]+.[0-9]+", "v3.1.0"));
    assert!(Glob::matches("*.jsx?", "page.js"));
    assert!(Glob::matches("*.jsx?", "page.jsx"));
    assert!(Glob::matches("**/README.md", "README.md"));
    assert!(Glob::matches("**/README.md", "docs/README.md"));
    assert!(Glob::matches("**.js", "a/b/c.js"));
}

#[test]
fn lists_with_exclusions() {
    let list = |patterns: &[&str]| patterns.iter().map(ToString::to_string).collect::<Vec<_>>();
    let pats = list(&["releases/**", "!releases/**-alpha"]);
    assert!(Glob::filter(&pats, "releases/10"));
    assert!(!Glob::filter(&pats, "releases/10-alpha"));
    let pats = list(&["releases/**", "!releases/**-alpha", "releases/beta-alpha"]);
    assert!(Glob::filter(&pats, "releases/beta-alpha"));
    assert!(!Glob::filter(&list(&[]), "main"));
}
