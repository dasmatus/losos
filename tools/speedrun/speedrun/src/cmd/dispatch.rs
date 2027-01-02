//! From parsed arguments to the command that runs them.

use super::{Cli, Cmd, RepoInit};
use crate::error::Result;
use crate::http::Target;
use crate::repo::{FsStore, Repo};
use std::path::{Path, PathBuf};

/// What a command runs with: the number of worker threads it asked for.
pub(crate) struct Session {
    explicit: usize,
}

impl Session {
    pub(crate) fn with_jobs(explicit: usize) -> Self {
        Self { explicit }
    }

    /// The workers asked for, or one per core (at most eight) when 0. Asked
    /// only by commands that use threads: finding the cores reads cgroups.
    pub(crate) fn jobs(&self) -> usize {
        if self.explicit > 0 {
            self.explicit
        } else {
            std::thread::available_parallelism()
                .map_or(1, std::num::NonZero::get)
                .clamp(1, 8)
        }
    }
}

impl Cli {
    /// Run the command these arguments name.
    pub(crate) fn run(self) -> Result<()> {
        let session = Session::with_jobs(self.jobs());
        match self.into_cmd() {
            Cmd::Init { path } => path.init_at().map(|_| ()),
            Cmd::Clone { src, dst } => {
                let dst = dst.unwrap_or_else(|| src.clone_dir_name());
                Target::parse(&src.to_string_lossy()).clone_into(&dst, session.jobs())
            }
            Cmd::Status => session.status(),
            Cmd::Diff => Repo::run_open(Repo::diff),
            Cmd::Snapshot => session.snapshot(),
            Cmd::Log { limit } => Repo::run_open(|repo, store| repo.log(store, limit)),
            Cmd::Workspace { cmd } => session.workspace(cmd),
            Cmd::Merge {
                workspace: Some(workspace),
                ..
            } => session.merge(&workspace),
            Cmd::Merge {
                workspace: None, ..
            } => session.merge_abort(),
            Cmd::Restore { snapshot } => session.restore(&snapshot),
            Cmd::Sync { cmd } => cmd.run(session.jobs()),
            Cmd::ImportGit { repo: path } => {
                let (repo, mut store) = Repo::open_or_init_current()?;
                repo.import_git(&mut store, session.jobs(), &path)
            }
            Cmd::ExportGit { target } => {
                Repo::run_open(|repo, store| repo.export_git(store, session.jobs(), &target))
            }
            Cmd::Remote { cmd } => cmd.run(),
            Cmd::Serve { cmd } => cmd.run(),
            Cmd::Mirror { cmd } => cmd.run(),
            Cmd::Check { all, force } => {
                Repo::run_open(|repo, store| repo.run_check(store, session.jobs(), all, force))
            }
            Cmd::Cache { cmd } => cmd.run(),
            Cmd::Bundle { cmd } => cmd.run(),
            Cmd::Verify => Repo::run_open(Repo::verify),
            Cmd::Gc => Repo::run_open(Repo::gc),
            Cmd::Watch { background, stop } => {
                Repo::run_open(|repo, _| repo.watch(background, stop))
            }
        }
    }
}

impl Repo {
    /// Opens the repository around the working folder and runs `command` on it.
    fn run_open(command: impl FnOnce(&Repo, &mut FsStore) -> Result<()>) -> Result<()> {
        let (repo, mut store) = Repo::open_current()?;
        command(&repo, &mut store)
    }

    /// The repository around the working folder, made there if there is none.
    fn open_or_init_current() -> Result<(Repo, FsStore)> {
        let cwd = std::env::current_dir()?;
        let repo = match Repo::discover(&cwd) {
            Ok(repo) => repo,
            Err(e) if e.code() == "speedrun::not-a-repo" => cwd.init_at()?,
            Err(e) => return Err(e),
        };
        let store = repo.store();
        Ok((repo, store))
    }
}

/// The folder a clone lands in when none is named.
trait CloneDirName {
    fn clone_dir_name(&self) -> PathBuf;
}

impl CloneDirName for Path {
    fn clone_dir_name(&self) -> PathBuf {
        let base = self
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .filter(|s| !s.is_empty() && s != ".")
            .unwrap_or_else(|| "speedrun-clone".to_string());
        let base = base.strip_suffix(".speedrun").unwrap_or(&base);
        PathBuf::from(base.strip_suffix(".git").unwrap_or(base))
    }
}
