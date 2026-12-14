//! From parsed arguments to the command that runs them.

use super::{Cli, CloneRepo, Cmd, RepoInit};
use crate::error::Result;
use crate::repo::{FsStore, Repo};
use std::path::{Path, PathBuf};

/// What a command runs with: the number of worker threads.
pub(crate) struct Session {
    pub(crate) jobs: usize,
}

impl Session {
    /// `explicit` workers, or one per core (at most eight) when it is 0.
    pub(crate) fn with_jobs(explicit: usize) -> Self {
        let jobs = if explicit > 0 {
            explicit
        } else {
            std::thread::available_parallelism()
                .map_or(1, std::num::NonZero::get)
                .clamp(1, 8)
        };
        Self { jobs }
    }
}

impl Cli {
    /// Run the command these arguments name.
    pub(crate) fn run(self) -> Result<()> {
        let session = Session::with_jobs(self.jobs);
        let jobs = session.jobs;
        match self.cmd {
            Cmd::Init { path } => path.init_at().map(|_| ()),
            Cmd::Clone { src, dst } => {
                let dst = dst.unwrap_or_else(|| src.clone_dir_name());
                src.clone_repo(&dst, jobs)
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
            Cmd::Sync { cmd } => cmd.run(jobs),
            Cmd::ImportGit { repo: path } => {
                let (repo, mut store) = Repo::open_or_init_current()?;
                repo.import_git(&mut store, jobs, &path)
            }
            Cmd::ExportGit { target } => {
                Repo::run_open(|repo, store| repo.export_git(store, jobs, &target))
            }
            Cmd::Remote { cmd } => cmd.run(),
            Cmd::Check { all, force } => {
                Repo::run_open(|repo, store| repo.run_check(store, jobs, all, force))
            }
            Cmd::Cache { cmd } => cmd.run(),
            Cmd::Verify => Repo::run_open(Repo::verify),
            Cmd::Gc => Repo::run_open(Repo::gc),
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
            Err(e) if e.code == "speedrun::not-a-repo" => cwd.init_at()?,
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
        PathBuf::from(base.strip_suffix(".speedrun").unwrap_or(&base))
    }
}
