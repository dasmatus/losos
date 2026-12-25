//! `speedrun sync push-git`: export to a throwaway bare repository
//! and push that with git.

use crate::prelude::*;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::error::{Fail, Result};
use crate::repo::{FsStore, Repo};

impl Repo {
    pub(crate) fn push_git(
        &self,
        store: &mut FsStore,
        jobs: usize,
        target_arg: &str,
    ) -> Result<()> {
        let mut target = self.resolve_target(target_arg);
        // A local path target that does not exist yet becomes a fresh
        // bare repo, mirroring `sync push`; URLs (LosOS Repos, ssh) are
        // assumed to exist on the far side. git pushes from inside the
        // scratch repository, so a relative path is made absolute first.
        let local_target = !target.contains("://") && !target.contains('@');
        if local_target {
            target = std::path::absolute(&target)?.display().to_string();
        }
        if local_target && !Path::new(&target).exists() {
            (Path::new(&target)).init_bare("speedrun::push-git")?;
        }
        let tmp = std::env::temp_dir().scratch_dir("push")?;
        let result = self.export_and_push(store, jobs, &tmp.join("repo.git"), &target);
        let _ = fs::remove_dir_all(&tmp);
        result?;
        if local_target {
            (Path::new(&target)).adopt_head(&self.main_branch())?;
        }
        out!("pushed to {target}");
        Ok(())
    }

    /// Export into `bare`, then push each workspace's branch to `target`.
    fn export_and_push(
        &self,
        store: &mut FsStore,
        jobs: usize,
        bare: &Path,
        target: &str,
    ) -> Result<()> {
        let done = self.export_into(store, jobs, bare)?;
        let rev = self.branch_of_workspace();
        let mut cmd = Command::new("git");
        cmd.arg("-C").arg(bare).args(["push", "-q", target]);
        for (name, _) in done.heads() {
            let branch = rev.branch_name(name);
            cmd.arg(format!("refs/heads/{branch}:refs/heads/{branch}"));
        }
        let out = cmd.output().map_err(super::run::GitMissing::git_missing)?;
        if out.status.success() {
            Ok(())
        } else {
            Err(
                Fail::new("speedrun::push-git", format!("git push to {target} failed"))
                    .help(out.stderr.stderr_help()),
            )
        }
    }
}

/// A fresh directory under this one, named for the process and moment.
pub(crate) trait ScratchDir {
    fn scratch_dir(&self, label: &str) -> Result<PathBuf>;
}

impl ScratchDir for Path {
    fn scratch_dir(&self, label: &str) -> Result<PathBuf> {
        let nanos = std::time::SystemTime::now().epoch_nanos();
        let tmp = self.join(format!("speedrun-{label}-{}-{nanos}", std::process::id()));
        fs::create_dir_all(&tmp)?;
        Ok(tmp)
    }
}
