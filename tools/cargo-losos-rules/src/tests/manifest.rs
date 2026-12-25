//! Rule 6, the workspace's lints in every member.

use crate::manifest::ManifestCheck;

#[test]
fn inheriting_the_workspace_lints_passes() {
    let toml = "[package]\nname = \"thing\"\n\n[lints]\nworkspace = true\n";
    assert_eq!(ManifestCheck::check(toml), [] as [crate::rule::Finding; 0]);
}

#[test]
fn a_missing_lints_table_fails() {
    let found = ManifestCheck::check("[package]\nname = \"thing\"\n");
    assert_eq!(found.len(), 1);
    assert_eq!(*found[0].what(), "no `[lints] workspace = true`");
}

#[test]
fn local_lint_tables_fail() {
    let toml = "[lints.rust]\nunsafe_code = \"forbid\"\n\n[lints.clippy]\nall = \"warn\"\n";
    assert_eq!(ManifestCheck::check(toml).len(), 3);
    let mixed = "[lints]\nworkspace = true\nrust.unsafe_code = \"forbid\"\n";
    assert_eq!(ManifestCheck::check(mixed).len(), 1);
}
