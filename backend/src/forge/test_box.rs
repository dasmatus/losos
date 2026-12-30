//! A throwaway LosOS Repos for unit tests: its state in a folder of the
//! test's own, the real `git`, no speedrun and nobody vouched for.

use std::path::Path;

use super::db::Store;
use super::gitcmd::Git;
use super::importing::Importing;
use super::pictures::linked::LinkedPictures;
use super::reviewer::worker::Handle;
use super::server::State;
use super::{matrix, Config, Outside, Programs};

/// The admin token of every test box.
pub(crate) fn admin_token() -> String {
    "test-admin-token-of-a-throwaway-box".to_string()
}

/// A box whose state is `dir`, which push-to-create is on for.
pub(crate) fn state_at(dir: &Path) -> State {
    let at = |program: &str| dir.join(program).display().to_string();
    let config = Config {
        state_dir: dir.to_path_buf(),
        git: "git".into(),
        speedrun: None,
        hooks: None,
        require_sign_in: false,
        default_private: true,
        push_create: true,
        base_path: "/repos".into(),
        matrix: matrix::MatrixConfig::default(),
        // A test that wants another site puts programs of its own there.
        outside: Outside::Programs(Programs::new(at("curl"), at("git"))),
    };
    config.make_folders().unwrap();
    State::build()
        .config(config)
        .store(Store::open(&dir.join("git.db")).unwrap())
        .git(Git::new("git", dir))
        .admin_hash(super::db::token_hash(&admin_token()))
        .reviewer(Handle::from_env())
        .linked_pictures(LinkedPictures::default())
        .importing(Importing::default())
        .done()
}
