//! Glob and ignore patterns.

use speedrun_core::glob::{glob_match, matches_ignore, IgnoreSet};
use tear_pbt::prelude::*;

pub(crate) fn word() -> Gen<String> {
    gens::alphanumeric().min_len(1).max_len(6)
}

#[tear_pbt::test]
fn glob_wildcards_match_what_they_stand_for() {
    property((word(), word(), word()), |_cx, (a, b, c)| {
        prop_assert!(glob_match(&a, &a));
        prop_assert!(!glob_match(&a, &format!("{a}x")));
        prop_assert!(glob_match("*", &a) && glob_match("*", ""));
        prop_assert!(glob_match(&format!("*.{b}"), &format!("{a}.{b}")));
        prop_assert!(glob_match(&format!("{a}*{c}"), &format!("{a}{b}{c}")));
        let q = format!("{a}?");
        prop_assert!(glob_match(&q, &format!("{a}z")));
        prop_assert!(!glob_match(&q, &a));
        prop_assert!(glob_match(&format!("**/{c}"), &format!("{a}/{b}/{c}")));
    })
    .check();
}

#[tear_pbt::test]
fn ignore_patterns_match_names_anywhere_and_anchors_at_the_root() {
    property((word(), word(), word()), |_cx, (dir, name, rest)| {
        let deep = format!("{dir}/{name}/{rest}");
        prop_assert!(matches_ignore(&name, &deep));
        // Not a match on a longer name, unless the directory is the name.
        prop_assert_eq!(
            matches_ignore(&name, &format!("{dir}/{name}x")),
            dir == name
        );
        prop_assert!(matches_ignore(&format!("/{name}"), &name));
        // An anchored name misses a nested one, unless the directory
        // is the name itself (then the path sits under it).
        prop_assert_eq!(
            matches_ignore(&format!("/{name}"), &format!("{dir}/{name}")),
            dir == name
        );
        prop_assert!(matches_ignore(
            &format!("{name}/"),
            &format!("{name}/{rest}")
        ));
        prop_assert!(matches_ignore(&format!("{dir}/{name}"), &deep));
        prop_assert!(!matches_ignore(&format!("# {name}"), &name));
        prop_assert!(!matches_ignore("", &name));
    })
    .check();
}

/// Pieces that make every kind of pattern the set compiles: literal
/// names, `*.x`, `x*`, `**/x`, anchored paths, `?`, comments.
pub(crate) const PATTERN_BITS: [&str; 12] = [
    "a", "b", "ab", "*", "?", "/", "**/", ".x", "#", "a/", "/b", "!",
];
pub(crate) const PATH_BITS: [&str; 7] = ["a", "b", "ab", "a.x", "ba", "abx", ""];

pub(crate) fn ignore_pattern() -> Gen<String> {
    gens::vec(gens::usize_range(0..=PATTERN_BITS.len() - 1), 0..=5)
        .map(|picks| picks.into_iter().map(|i| PATTERN_BITS[i]).collect())
}

pub(crate) fn walk_path() -> Gen<String> {
    gens::vec(gens::usize_range(0..=PATH_BITS.len() - 1), 1..=4).map(|picks| {
        picks
            .into_iter()
            .map(|i| PATH_BITS[i])
            .collect::<Vec<_>>()
            .join("/")
    })
}

#[tear_pbt::test(runs = 2000)]
fn a_compiled_ignore_set_matches_what_its_patterns_match_one_by_one() {
    property(
        (gens::vec(ignore_pattern(), 0..=4), walk_path()),
        |_cx, (patterns, path)| {
            let one_by_one = patterns.iter().any(|p| matches_ignore(p, &path));
            prop_assert_eq!(IgnoreSet::new(&patterns).matches(&path), one_by_one);
        },
    )
    .example((vec!["**/target".to_string()], "target".to_string()))
    .example((vec!["**/target".to_string()], "a/target/b".to_string()))
    .example((vec!["/a/b".to_string()], "a/bc".to_string()))
    .example((vec!["a*/b".to_string()], "ab/b/c".to_string()))
    .check();
}
