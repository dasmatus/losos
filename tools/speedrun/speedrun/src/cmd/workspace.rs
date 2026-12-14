//! workspace: create, list, switch and drop workspaces.

use super::*;
use crate::error::{Fail, Result};
use crate::open;
use crate::repo::{checkout_tree, ensure_snapshot, valid_workspace_name, Repo};
use tracing::info;

pub(crate) fn cmd_workspace(jobs: usize, cmd: WorkspaceCmd) -> Result<()> {
    let (repo, mut store) = open()?;
    match cmd {
        WorkspaceCmd::List => {
            for name in repo.workspace_names()? {
                let head = repo.workspace_head(&name)?;
                let mark = if name == repo.workspace { "*" } else { " " };
                let short = head.map(|h| h.short()).unwrap_or_else(|| "-".into());
                out!(
                    "{mark} {name:<16} {short:<14} {}",
                    repo.worktree_root(&name).display()
                );
            }
            Ok(())
        }
        WorkspaceCmd::New { name } => {
            valid_workspace_name(&name)?;
            // Cheap probes first: a duplicate name must not pay for
            // a snapshot scan (which may even create a commit) on
            // its way to being rejected.
            let root = repo.worktree_root(&name);
            if root.exists() {
                return Err(Fail::new(
                    "speedrun::workspace-exists",
                    format!("workspace '{name}' already exists at {}", root.display()),
                ));
            }
            if repo.ref_path(&name).exists() {
                return Err(Fail::new(
                    "speedrun::workspace-exists",
                    format!("workspace '{name}' already has a ref"),
                )
                .help("pick another name, or remove it with `speedrun workspace remove`"));
            }
            let snap = ensure_snapshot(&repo, &mut store, jobs)?;
            let view = repo.workspace_view(&name)?;
            if let Some(head) = snap.head {
                repo.set_workspace_head(&name, head)?;
                checkout_tree(&view, &mut store, snap.tree, None, jobs)?;
            }
            info!(workspace = %name, "workspace created");
            out!("{}", root.display());
            Ok(())
        }
        WorkspaceCmd::Switch { name } => {
            // The is_dir probe is the real condition (a ref-only
            // workspace has no worktree to cd to); the name check
            // only guards path traversal out of .workspaces/.
            let name_ok = name == "main" || valid_workspace_name(&name).is_ok();
            if name_ok {
                let root = repo.worktree_root(&name);
                if root.is_dir() {
                    out!("{}", root.display());
                    return Ok(());
                }
            }
            Err(
                Fail::new("speedrun::no-workspace", format!("no workspace '{name}'"))
                    .help("list them with `speedrun workspace list`"),
            )
        }
        WorkspaceCmd::Remove { name, force } => {
            if name == "main" {
                return Err(Fail::new(
                    "speedrun::remove-main",
                    "the main workspace cannot be removed",
                ));
            }
            let root = repo.worktree_root(&name);
            if !force && root.is_dir() {
                let view = Repo {
                    root: root.clone(),
                    main_root: repo.main_root.clone(),
                    common: repo.common.clone(),
                    workspace: name.clone(),
                    is_main: false,
                };
                let snap = ensure_snapshot(&view, &mut store, jobs)?;
                if snap.created {
                    if let Some(h) = snap.head {
                        out!(
                            "preserved final snapshot {} of workspace '{name}' (its objects stay in the store until gc)",
                            h.short()
                        );
                    }
                }
            }
            if root.exists() {
                std::fs::remove_dir_all(&root)?;
            }
            let _ = std::fs::remove_file(repo.ref_path(&name));
            let _ = std::fs::remove_dir_all(repo.meta_dir(&name));
            out!("removed workspace '{name}'");
            Ok(())
        }
    }
}
