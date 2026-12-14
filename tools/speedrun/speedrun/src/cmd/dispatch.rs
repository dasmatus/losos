//! From parsed arguments to the command that runs them.

use super::*;
use crate::error::{Fail, Result};
use crate::repo::{init_at, Repo};
use crate::{cache, checkrun, git, open, resolve_jobs, sync};
use std::path::PathBuf;

pub(crate) fn run(cli: Cli) -> Result<()> {
    let jobs = resolve_jobs(cli.jobs);
    match cli.cmd {
        Cmd::Init { path } => {
            init_at(&path)?;
            Ok(())
        }
        Cmd::Clone { src, dst } => {
            let dst = match dst {
                Some(d) => d,
                None => {
                    let base = src
                        .file_name()
                        .map(|s| s.to_string_lossy().into_owned())
                        .filter(|s| !s.is_empty() && s != ".")
                        .unwrap_or_else(|| "speedrun-clone".to_string());
                    let base = base.strip_suffix(".speedrun").unwrap_or(&base).to_string();
                    PathBuf::from(base)
                }
            };
            sync::clone(&src, &dst, jobs)
        }
        Cmd::Status => cmd_status(jobs),
        Cmd::Diff => cmd_diff(),
        Cmd::Snapshot => cmd_snapshot(jobs),
        Cmd::Log { limit } => cmd_log(limit),
        Cmd::Workspace { cmd } => cmd_workspace(jobs, cmd),
        Cmd::Merge {
            workspace: Some(workspace),
            ..
        } => cmd_merge(jobs, workspace),
        Cmd::Merge {
            workspace: None, ..
        } => cmd_merge_abort(jobs),
        Cmd::Restore { snapshot } => cmd_restore(jobs, snapshot),
        Cmd::Sync { cmd } => {
            let (repo, mut store) = open()?;
            match cmd {
                SyncCmd::Push { remote } => {
                    let target = repo.resolve_target(&remote);
                    sync::push(&repo, &mut store, jobs, &PathBuf::from(target))
                }
                SyncCmd::Pull { remote } => {
                    let target = repo.resolve_target(&remote);
                    sync::pull(&repo, &mut store, jobs, &PathBuf::from(target))
                }
                SyncCmd::PushGit { remote } => git::push_git(&repo, &mut store, jobs, &remote),
            }
        }
        Cmd::ImportGit { repo: path } => {
            let cwd = std::env::current_dir()?;
            let (repo, mut store) = match Repo::discover(&cwd) {
                Ok(r) => {
                    let s = r.store();
                    (r, s)
                }
                Err(e) if e.code == "speedrun::not-a-repo" => {
                    let r = init_at(&cwd)?;
                    let s = r.store();
                    (r, s)
                }
                Err(e) => return Err(e),
            };
            git::import_git(&repo, &mut store, jobs, &path)
        }
        Cmd::ExportGit { target } => {
            let (repo, mut store) = open()?;
            git::export_git(&repo, &mut store, jobs, &target)
        }
        Cmd::Remote { cmd } => {
            let (repo, _) = open()?;
            let mut remotes = repo.remotes();
            match cmd {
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
        Cmd::Check { all, force } => {
            let (repo, mut store) = open()?;
            checkrun::run_check(&repo, &mut store, jobs, all, force)
        }
        Cmd::Cache { cmd } => {
            let (repo, mut store) = open()?;
            match cmd {
                CacheCmd::Key { files } => {
                    out!("{}", cache::key_from_files(&files)?);
                    Ok(())
                }
                CacheCmd::Put { name, key, paths } => {
                    cache::put(&repo, &mut store, &name, &key, &paths)
                }
                CacheCmd::Get {
                    name,
                    key,
                    latest,
                    dest,
                } => cache::get(&repo, &mut store, &name, key.as_deref(), latest, &dest),
                CacheCmd::List => cache::list(&repo, &mut store),
                CacheCmd::Stats => {
                    let _ = &store;
                    cache::stats(&repo)
                }
                CacheCmd::Prune { max_age_days } => cache::prune(&repo, max_age_days),
            }
        }
        Cmd::Verify => cmd_verify(),
        Cmd::Gc => cmd_gc(),
    }
}
