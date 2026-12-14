//! `speedrun sync push-git`: export to a throwaway bare repository
//! and push that with git.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::export::export_into;
use super::names::{branch_name, branch_of_workspace, main_branch};
use super::run::{adopt_head, git_missing, init_bare, stderr_help};
use crate::error::{Fail, Result};
use crate::repo::{FsStore, Repo};

pub fn push_git(repo: &Repo, store: &mut FsStore, jobs: usize, target_arg: &str) -> Result<()> {
    let mut target = repo.resolve_target(target_arg);
    // A local path target that does not exist yet becomes a fresh
    // bare repo, mirroring `sync push`; URLs (LosOS Repos, ssh) are
    // assumed to exist on the far side. git pushes from inside the
    // scratch repository, so a relative path is made absolute first.
    let local_target = !target.contains("://") && !target.contains('@');
    if local_target {
        target = std::path::absolute(&target)?.display().to_string();
    }
    if local_target && !Path::new(&target).exists() {
        init_bare(Path::new(&target), "speedrun::push-git")?;
    }
    let tmp = scratch_dir()?;
    let result = export_and_push(repo, store, jobs, &tmp.join("repo.git"), &target);
    let _ = fs::remove_dir_all(&tmp);
    result?;
    if local_target {
        adopt_head(Path::new(&target), &main_branch(repo))?;
    }
    out!("pushed to {target}");
    Ok(())
}

fn scratch_dir() -> Result<PathBuf> {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let unique = format!("speedrun-push-{}-{nanos}", std::process::id());
    let tmp = std::env::temp_dir().join(unique);
    fs::create_dir_all(&tmp)?;
    Ok(tmp)
}

/// Export into `bare`, then push each workspace's branch to `target`.
fn export_and_push(
    repo: &Repo,
    store: &mut FsStore,
    jobs: usize,
    bare: &Path,
    target: &str,
) -> Result<()> {
    let done = export_into(repo, store, jobs, bare)?;
    let rev = branch_of_workspace(repo);
    let mut cmd = Command::new("git");
    cmd.arg("-C").arg(bare).args(["push", "-q", target]);
    for (name, _) in &done.heads {
        let branch = branch_name(&rev, name);
        cmd.arg(format!("refs/heads/{branch}:refs/heads/{branch}"));
    }
    let out = cmd.output().map_err(git_missing)?;
    if out.status.success() {
        Ok(())
    } else {
        Err(
            Fail::new("speedrun::push-git", format!("git push to {target} failed"))
                .help(stderr_help(&out.stderr)),
        )
    }
}
