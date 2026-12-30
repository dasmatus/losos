//! Real Git repositories, each damaged one way a stopped machine does it.

use super::ConfigHealth;
use crate::io_backend::Paths;
use std::path::{Path, PathBuf};
use std::process::Command;

mod lost_files;

/// A configuration with two commits, in a directory of its own.
struct Damaged {
    dir: tempfile::TempDir,
    paths: Paths,
}

impl Damaged {
    fn fresh() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let mut paths = Paths::from_env();
        paths.config_dir = dir.path().join("nixos");
        paths.state_dir = dir.path().join("state");
        std::fs::create_dir_all(paths.config_dir.join("modules")).unwrap();
        std::fs::create_dir_all(&paths.state_dir).unwrap();
        let config = Self { dir, paths };
        config.git(&["init", "-q", "-b", "master"]);
        std::fs::write(config.file("flake.nix"), "{ outputs = _: { }; }\n").unwrap();
        config.commit("installed", "_: { }\n");
        config.commit("changed", "_: { a = 1; }\n");
        config
    }

    fn file(&self, name: &str) -> PathBuf {
        self.paths.config_dir.join(name)
    }

    fn commit(&self, subject: &str, overrides: &str) {
        std::fs::write(self.file("modules/overrides.nix"), overrides).unwrap();
        self.git(&["add", "-A"]);
        self.git(&["commit", "-q", "-m", subject]);
    }

    fn git(&self, args: &[&str]) -> String {
        let out = Command::new("git")
            .arg("-C")
            .arg(&self.paths.config_dir)
            .args(["-c", "user.name=box", "-c", "user.email=box@localhost"])
            .args(args)
            .env("HOME", self.dir.path())
            .env_remove("GIT_DIR")
            .env_remove("GIT_INDEX_FILE")
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}: {out:?}");
        String::from_utf8(out.stdout).unwrap().trim().to_string()
    }

    fn object(&self, rev: &str) -> PathBuf {
        let sha = self.git(&["rev-parse", rev]);
        self.file(&format!(".git/objects/{}/{}", &sha[..2], &sha[2..]))
    }

    fn empty(path: &Path) {
        std::fs::remove_file(path).unwrap();
        std::fs::write(path, "").unwrap();
    }

    fn heal(&self) -> bool {
        ConfigHealth::new(&self.paths).heal().unwrap()
    }

    /// Repaired, the setting kept, a commit works, and it stays whole.
    fn assert_healed(&self) {
        assert!(self.heal(), "the damage was not seen");
        let overrides = std::fs::read_to_string(self.file("modules/overrides.nix")).unwrap();
        assert_eq!(overrides, "_: { a = 1; }\n");
        self.git(&["add", "-A"]);
        self.git(&["commit", "-q", "--allow-empty", "-m", "after"]);
        assert_eq!(self.git(&["status", "--porcelain"]), "");
        assert!(!self.heal(), "still damaged after the repair");
    }

    fn subjects(&self) -> Vec<String> {
        let log = self.git(&["log", "--format=%s"]);
        log.lines().map(str::to_string).collect()
    }
}

#[test]
fn a_whole_repository_is_left_alone() {
    let config = Damaged::fresh();
    let head = config.git(&["rev-parse", "HEAD"]);
    assert!(!config.heal());
    assert_eq!(config.git(&["rev-parse", "HEAD"]), head);
}

#[test]
fn an_emptied_branch_comes_back_with_its_history() {
    let config = Damaged::fresh();
    Damaged::empty(&config.file(".git/refs/heads/master"));
    config.assert_healed();
    assert_eq!(config.subjects(), ["after", "changed", "installed"]);
}

#[test]
fn an_emptied_commit_costs_only_that_commit() {
    let config = Damaged::fresh();
    Damaged::empty(&config.object("HEAD"));
    config.assert_healed();
    assert_eq!(config.subjects(), ["after", "installed"]);
}

#[test]
fn an_emptied_file_object_is_written_again() {
    let config = Damaged::fresh();
    Damaged::empty(&config.object("HEAD:modules/overrides.nix"));
    config.assert_healed();
    assert_eq!(config.subjects(), ["after", "changed", "installed"]);
}

#[test]
fn an_emptied_head_or_index_is_made_again() {
    for file in [".git/HEAD", ".git/index"] {
        let config = Damaged::fresh();
        Damaged::empty(&config.file(file));
        config.assert_healed();
        assert_eq!(config.subjects(), ["after", "changed", "installed"]);
    }
}

#[test]
fn settings_emptied_with_the_branch_come_back_from_the_last_commit() {
    let config = Damaged::fresh();
    Damaged::empty(&config.file("modules/overrides.nix"));
    Damaged::empty(&config.file(".git/refs/heads/master"));
    config.assert_healed();
}

#[test]
fn a_history_lost_whole_is_started_over_with_the_files_kept() {
    let config = Damaged::fresh();
    let lost = [config.object("HEAD"), config.object("HEAD~1^{tree}")];
    for object in lost {
        Damaged::empty(&object);
    }
    config.assert_healed();
    assert_eq!(config.subjects(), ["after"]);
}

#[test]
fn a_lost_mark_of_the_published_tree_starts_over_so_updates_go_on() {
    let config = Damaged::fresh();
    config.git(&["update-ref", super::UPSTREAM_REF, "HEAD"]);
    config.git(&["update-ref", super::FOLLOWED_REF, "HEAD"]);
    Damaged::empty(&config.file(".git/refs/losos/followed"));
    config.assert_healed();
    assert_eq!(config.subjects(), ["after"]);
}

#[test]
fn a_lock_is_damage_only_once_it_is_old() {
    let config = Damaged::fresh();
    let lock = std::fs::File::create(config.file(".git/index.lock")).unwrap();
    assert!(!config.heal(), "a running git was taken for a dead one");
    let hour_ago = std::time::SystemTime::now() - std::time::Duration::from_secs(3600);
    lock.set_modified(hour_ago).unwrap();
    config.assert_healed();
}

#[test]
fn a_missing_repository_is_made() {
    let config = Damaged::fresh();
    std::fs::remove_dir_all(config.file(".git")).unwrap();
    config.assert_healed();
}
