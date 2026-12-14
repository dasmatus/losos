//! The subcommand groups: sync, remote and cache each run themselves.

use super::{CacheCmd, FileKey, RemoteCmd, SyncCmd};
use crate::error::{Fail, Result};
use crate::repo::Repo;
use std::path::PathBuf;

impl SyncCmd {
    /// Push to, pull from or push Git to a remote, with `jobs` workers.
    pub(crate) fn run(self, jobs: usize) -> Result<()> {
        let (repo, mut store) = Repo::open_current()?;
        match self {
            SyncCmd::Push { remote } => {
                let target = repo.resolve_target(&remote);
                repo.push(&mut store, jobs, &PathBuf::from(target))
            }
            SyncCmd::Pull { remote } => {
                let target = repo.resolve_target(&remote);
                repo.pull(&mut store, jobs, &PathBuf::from(target))
            }
            SyncCmd::PushGit { remote } => repo.push_git(&mut store, jobs, &remote),
        }
    }
}

impl RemoteCmd {
    /// Add, list or remove a named remote.
    pub(crate) fn run(self) -> Result<()> {
        let (repo, _) = Repo::open_current()?;
        let mut remotes = repo.remotes();
        match self {
            RemoteCmd::Add { name, target } => {
                remotes.insert(name.clone(), target.clone());
                repo.save_remotes(&remotes)?;
                out!("remote {name} -> {target}");
            }
            RemoteCmd::List => {
                for (name, target) in &remotes {
                    out!("{name}\t{target}");
                }
            }
            RemoteCmd::Remove { name } => {
                if remotes.remove(&name).is_none() {
                    return Err(Fail::new(
                        "speedrun::no-remote",
                        format!("no remote named {name:?}"),
                    ));
                }
                repo.save_remotes(&remotes)?;
                out!("removed remote {name}");
            }
        }
        Ok(())
    }
}

impl CacheCmd {
    /// Work with the content-addressed build cache.
    pub(crate) fn run(self) -> Result<()> {
        if let CacheCmd::Key { files } = &self {
            out!("{}", files.key_from_files()?);
            return Ok(());
        }
        let (repo, mut store) = Repo::open_current()?;
        match self {
            CacheCmd::Key { .. } => Ok(()),
            CacheCmd::Put { name, key, paths } => repo.cache_put(&mut store, &name, &key, &paths),
            CacheCmd::Get {
                name,
                key,
                latest,
                dest,
            } => repo.cache_get(&mut store, &name, key.as_deref(), latest, &dest),
            CacheCmd::List => repo.cache_list(&mut store),
            CacheCmd::Stats => {
                repo.cache_stats();
                Ok(())
            }
            CacheCmd::Prune { max_age_days } => repo.cache_prune(max_age_days),
        }
    }
}
