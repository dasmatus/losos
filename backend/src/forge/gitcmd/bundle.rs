//! Taking in everything another repository has, as a git bundle.

use super::Git;
use std::fmt::Write as _;
use std::path::Path;
use std::process::Stdio;

impl Git {
    /// Put what `bundle` holds into the empty repository at `repo`, its
    /// branches and tags under their own names.
    pub(crate) fn take_bundle(&self, repo: &Path, bundle: Stdio) -> anyhow::Result<()> {
        let args = ["bundle", "unbundle", "-"];
        let out = self.at(repo, &args).stdin(bundle).output()?;
        let refs = Self::printed("bundle", &out)?;
        let mut moves = String::new();
        for (commit, name) in refs.lines().filter_map(|line| line.split_once(' ')) {
            if name.starts_with("refs/") {
                writeln!(moves, "update {name} {commit}")?;
            }
        }
        self.run_with_input(repo, &["update-ref", "--stdin"], &[], moves.as_bytes())
            .map(|_| ())
    }

    /// Branch `branch` at what `name`, any ref, points at.
    pub(crate) fn branch_at(&self, repo: &Path, branch: &str, name: &str) -> anyhow::Result<()> {
        let branch = format!("refs/heads/{branch}");
        self.run(repo, &["update-ref", &branch, name]).map(|_| ())
    }
}
