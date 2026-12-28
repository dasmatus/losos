//! The daemon's side pointed at LosOS Repos, and the owner's clone of an app.

use super::*;

/// A file of the owner's clone.
pub(crate) fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap()
}

/// The daemon's side, pointed at LosOS Repos on `port` through its environment.
pub(crate) fn the_box(dir: &Path, port: u16, git_state: &Path) -> IoLosos {
    std::env::set_var("LOSOS_CONFIG_REPO", "notshared/losos-config");
    std::env::set_var("LOSOS_REPOS_URL", format!("http://127.0.0.1:{port}"));
    std::env::set_var("LOSOS_REPOS_TOKEN_FILE", git_state.join("admin-token"));
    std::env::remove_var("LOSOS_CONFIG_REMOTE_URL");
    let state_dir = dir.join("state");
    std::fs::create_dir_all(&state_dir).unwrap();
    IoLosos::new(
        Paths::build()
            .state_dir(state_dir)
            .overrides_file(dir.join("overrides.nix"))
            .flake_ref("/etc/nixos#install".to_string())
            .config_dir(dir.join("etc-nixos"))
            .options_file(dir.join("no-such-options.json"))
            .done(),
    )
}

/// Clone the app's repository from `url` into `dir`, and check what it holds.
pub(crate) fn check_clone(dir: &Path, url: &str) -> std::path::PathBuf {
    git(dir, &["clone", "-q", url, "clone"]);
    let clone = dir.join("clone");
    assert_eq!(read(&clone.join("app.jsx")), SOURCE);
    assert!(read(&clone.join("README.md")).starts_with("# Chores"));
    let meta: serde_json::Value =
        serde_json::from_str(&read(&clone.join("losos-app.json"))).unwrap();
    assert_eq!(meta["name"], "Chores");
    assert_eq!(git(&clone, &["log", "-1", "--format=%s"]), "Make Chores");
    clone
}
