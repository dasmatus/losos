//! `speedrun export-git`: every workspace into a git repository,
//! through `git fast-import`.

use std::io::{BufWriter, Write};
use std::path::Path;
use std::process::{Command, Stdio};

use super::names::main_branch;
use super::run::{adopt_head, git_missing, git_output, init_bare, stderr_help};
use super::stream::{export_stream, Exported};
use crate::error::{Fail, Result};
use crate::repo::{ensure_snapshot, FsStore, Repo};

pub fn export_git(repo: &Repo, store: &mut FsStore, jobs: usize, target: &Path) -> Result<()> {
    let done = export_into(repo, store, jobs, target)?;
    out!(
        "exported {} workspace(s), {} commit(s) to git repository {}",
        done.workspaces,
        done.commits,
        target.display()
    );
    Ok(())
}

/// Export into `target`, made a bare repository if missing.
pub(crate) fn export_into(
    repo: &Repo,
    store: &mut FsStore,
    jobs: usize,
    target: &Path,
) -> Result<Exported> {
    ensure_snapshot(repo, store, jobs)?;
    if !target.exists() {
        init_bare(target, "speedrun::export-git")?;
    } else if git_output(target, &["rev-parse", "--git-dir"]).is_err() {
        return Err(Fail::new(
            "speedrun::export-git",
            format!("{} is not a git repository", target.display()),
        ));
    }
    let mut child = Command::new("git")
        .arg("-C")
        .arg(target)
        .args(["fast-import", "--quiet"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(git_missing)?;
    let Some(stdin) = child.stdin.take() else {
        return Err(Fail::new(
            "speedrun::export-git",
            "git fast-import gave no stdin",
        ));
    };
    // fast-import reads a stream; unbuffered writeln! per line is a
    // syscall per commit line. Buffer, and flush by dropping into
    // the child.
    let mut buffered = BufWriter::with_capacity(8 * 1024, stdin);
    let streamed = export_stream(repo, store, &mut buffered);
    let flushed = buffered.flush().map_err(Fail::from);
    drop(buffered);
    let out = child.wait_with_output().map_err(Fail::from)?;
    // Git's own rejection explains a broken pipe better than the
    // pipe error does: surface it first when the child failed.
    if !out.status.success() {
        return Err(Fail::new("speedrun::export-git", "git fast-import failed")
            .help(stderr_help(&out.stderr)));
    }
    let done = streamed?;
    flushed?;
    adopt_head(target, &main_branch(repo))?;
    Ok(done)
}
