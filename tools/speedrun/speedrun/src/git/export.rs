//! `speedrun export-git`: every workspace into a git repository,
//! through `git fast-import`.

use crate::prelude::*;
use std::io::{BufWriter, Write};
use std::path::Path;
use std::process::{Command, Stdio};

use super::stream::Exported;
use crate::error::{Fail, Result};
use crate::repo::{FsStore, Repo};

impl Repo {
    pub(crate) fn export_git(&self, store: &mut FsStore, jobs: usize, target: &Path) -> Result<()> {
        let done = self.export_into(store, jobs, target)?;
        out!(
            "exported {} workspace(s), {} commit(s) to git repository {}",
            done.workspaces(),
            done.commits(),
            target.display()
        );
        Ok(())
    }

    /// Export into `target`, made a bare repository if missing.
    pub(crate) fn export_into(
        &self,
        store: &mut FsStore,
        jobs: usize,
        target: &Path,
    ) -> Result<Exported> {
        self.ensure_snapshot(store, jobs)?;
        if !target.exists() {
            target.init_bare("speedrun::export-git")?;
        } else if target.git_output(&["rev-parse", "--git-dir"]).is_err() {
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
            .map_err(super::run::GitMissing::git_missing)?;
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
        let streamed = self.export_stream(store, &mut buffered);
        let flushed = buffered.flush().map_err(Fail::from);
        drop(buffered);
        let out = child.wait_with_output().map_err(Fail::from)?;
        // Git's own rejection explains a broken pipe better than the
        // pipe error does: surface it first when the child failed.
        if !out.status.success() {
            return Err(Fail::new("speedrun::export-git", "git fast-import failed")
                .help(out.stderr.stderr_help()));
        }
        let done = streamed?;
        flushed?;
        target.adopt_head(&self.main_branch())?;
        Ok(done)
    }
}
