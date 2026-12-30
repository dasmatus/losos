//! Files a power cut emptied while the repository stayed whole.

use super::{ConfigHealth, Damaged};
use crate::io_backend::{FOLLOWED_REF, UPSTREAM_REF};

/// What a box of an older build is in: the follow's files were emptied, and
/// the next commit recorded them empty.
fn committed_empty(by: &str) -> Damaged {
    let config = Damaged::fresh();
    Damaged::empty(&config.file("flake.nix"));
    Damaged::empty(&config.file("modules/overrides.nix"));
    config.git(&["add", "-A"]);
    let mail = format!("user.email={by}");
    config.git(&["-c", &mail, "commit", "-q", "-m", "Uncommitted changes"]);
    config
}

#[test]
fn files_emptied_beside_a_whole_repository_come_back() {
    let config = Damaged::fresh();
    Damaged::empty(&config.file("modules/overrides.nix"));
    Damaged::empty(&config.file("flake.nix"));
    config.assert_healed();
    assert_eq!(config.subjects(), ["after", "changed", "installed"]);
}

#[test]
fn files_the_box_committed_empty_come_back() {
    let config = committed_empty("lososd@localhost");
    config.assert_healed();
    let flake = std::fs::read_to_string(config.file("flake.nix")).unwrap();
    assert_eq!(flake, "{ outputs = _: { }; }\n");
}

#[test]
fn a_file_someone_emptied_in_a_clone_stays_empty() {
    assert!(!committed_empty("someone@laptop").heal());
}

#[test]
fn a_file_the_published_tree_has_empty_stays_empty() {
    let config = committed_empty("lososd@localhost");
    config.git(&["update-ref", UPSTREAM_REF, "HEAD"]);
    config.git(&["update-ref", FOLLOWED_REF, "HEAD"]);
    assert!(!config.heal());
}

#[test]
fn emptied_settings_are_read_from_the_repository() {
    let mut config = Damaged::fresh();
    config.paths.overrides_file = config.file("modules/overrides.nix");
    Damaged::empty(&config.paths.overrides_file);
    let settings = ConfigHealth::new(&config.paths)
        .settings_put_back()
        .unwrap();
    assert_eq!(settings, "_: { a = 1; }\n");
}
