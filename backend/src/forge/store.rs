//! Where a repository's history really lives: a speedrun store.
//!
//! Every repository is a bare speedrun store, `<owner>/<name>.speedrun`,
//! beside the `<owner>/<name>.git` that git clients, the pages and
//! `losos-search` read. The `.git` is speedrun's export of the store,
//! SHA-1 for SHA-1 (`speedrun mirror`, which keeps the git bytes a
//! commit or tag came with, signatures included), so a clone made before
//! the switch keeps fetching and pushing as before.
//!
//! Git writes still land in the `.git` first, because that is where git
//! receives a push, a merge or a wiki page. A `reference-transaction`
//! hook, which git runs after any ref moves, starts `speedrun mirror
//! import` beside the write rather than inside it; the import reads only
//! what is new. A push over git's protocol runs without the hook (its
//! fork costs a few milliseconds a push) and the transport starts the
//! same import once git is done ([`import_later`]), so a git push takes
//! no longer than it did before the switch. Writes from speedrun clients go through `speedrun serve receive
//! --git-dir`, which under the store's lock first takes in anything git
//! received meanwhile, then moves the workspaces, then exports to the
//! `.git`: neither kind of push can undo the other.
//!
//! On every start [`reconcile`] makes the two sides agree: a `.git`
//! without a store is imported (the move of a box from before the
//! switch), a store without its `.git` is exported (a lost or deleted
//! export is rebuilt), and everything else is imported again, which
//! costs a few milliseconds when nothing changed. Nothing here deletes a
//! `.git`.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use super::Config;

/// `<name>.git` → `<name>.speedrun`.
pub fn store_of(git_dir: &Path) -> PathBuf {
    let name = git_dir
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let base = name.strip_suffix(".git").unwrap_or(&name);
    git_dir.with_file_name(format!("{base}.speedrun"))
}

/// The hook folder every git the server runs is pointed at
/// (`core.hooksPath`), or `None` when the server runs without speedrun.
pub fn hooks_dir(config: &Config) -> Option<PathBuf> {
    config
        .speedrun
        .as_ref()
        .map(|_| config.state_dir.join("hooks"))
}

fn quote(path: &Path) -> String {
    format!("'{}'", path.display().to_string().replace('\'', r"'\''"))
}

/// Write the `reference-transaction` hook for this binary of speedrun.
/// Written on every start, so it always names the speedrun the box runs
/// now. Only repositories under `repositories/` are mirrored (the seed
/// clone and scratch worktrees are not).
pub fn write_hook(config: &Config) -> anyhow::Result<()> {
    let (Some(speedrun), Some(dir)) = (config.speedrun.as_ref(), hooks_dir(config)) else {
        return Ok(());
    };
    std::fs::create_dir_all(&dir)?;
    let root = config.repositories();
    let path_line = match config.git.parent().filter(|p| !p.as_os_str().is_empty()) {
        Some(bin) => format!("PATH={}:\"$PATH\"; export PATH\n", quote(bin)),
        None => String::new(),
    };
    let script = format!(
        r#"#!/bin/sh
# Written by losos-repos on start; changes are lost.
[ "$1" = committed ] || exit 0
{path_line}# git runs a bare repository's hooks inside it; a worktree's (a
# merge's) are asked where their repository is.
case "$PWD" in
  *.git) dir=$PWD ;;
  *) dir=$(git rev-parse --path-format=absolute --git-common-dir 2>/dev/null) || exit 0 ;;
esac
case "$dir" in {root}/*.git) ;; *) exit 0 ;; esac
RUST_LOG=error {speedrun} mirror import --store "${{dir%.git}}.speedrun" "$dir" </dev/null >/dev/null 2>>{log} &
"#,
        root = quote(&root),
        speedrun = quote(speedrun),
        log = quote(&config.state_dir.join("speedrun-mirror.log")),
    );
    let path = dir.join("reference-transaction");
    let tmp = dir.join(".reference-transaction.tmp");
    std::fs::write(&tmp, script)?;
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o755))?;
    std::fs::rename(&tmp, &path)?;
    Ok(())
}

/// `PATH` for speedrun: the directory of the server's git first.
pub fn tool_path(config: &Config) -> String {
    let rest = std::env::var("PATH").unwrap_or_default();
    match config.git.parent().filter(|p| !p.as_os_str().is_empty()) {
        Some(bin) => format!("{}:{rest}", bin.display()),
        None => rest,
    }
}

fn mirror(config: &Config, verb: &str, git_dir: &Path) -> anyhow::Result<String> {
    let Some(speedrun) = config.speedrun.as_ref() else {
        return Ok(String::new());
    };
    let out = Command::new(speedrun)
        .args(["mirror", verb, "--store"])
        .arg(store_of(git_dir))
        .arg(git_dir)
        .env("RUST_LOG", "error")
        .env("PATH", tool_path(config))
        .stdin(Stdio::null())
        .output()?;
    if !out.status.success() {
        anyhow::bail!(
            "speedrun mirror {verb} {} failed: {}",
            git_dir.display(),
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// Bring the store in line with the `.git` (after a write git made
/// without the hook, such as a clone put in place).
pub fn import(config: &Config, git_dir: &Path) -> anyhow::Result<String> {
    mirror(config, "import", git_dir)
}

/// [`import`] on a thread of its own, for a push that should not wait
/// for it. The store's lock orders it with anything else on the store.
pub fn import_later(config: &Config, git_dir: &Path) {
    if config.speedrun.is_none() {
        return;
    }
    let config = config.clone();
    let git_dir = git_dir.to_path_buf();
    std::thread::spawn(move || {
        if let Err(e) = import(&config, &git_dir) {
            tracing::error!(repo = %git_dir.display(), error = %e, "a push did not reach the speedrun store; the next start retries");
        }
    });
}

/// Bring the `.git` in line with the store, creating it when missing.
pub fn export(config: &Config, git_dir: &Path) -> anyhow::Result<String> {
    mirror(config, "export", git_dir)
}

/// The store goes where its repository goes.
pub fn rename(from: &Path, to: &Path) {
    let (a, b) = (store_of(from), store_of(to));
    if a.exists() {
        if let Err(e) = std::fs::rename(&a, &b) {
            tracing::warn!(store = %a.display(), error = ?e, "the speedrun store stayed under the old name");
        }
    }
}

/// And is deleted with it.
pub fn remove(git_dir: &Path) {
    let store = store_of(git_dir);
    if store.exists() {
        if let Err(e) = std::fs::remove_dir_all(&store) {
            tracing::warn!(store = %store.display(), error = ?e, "the speedrun store stayed");
        }
    }
}

/// Make every repository's two sides agree; see the module comment.
pub fn reconcile(config: &Config) -> (usize, usize) {
    if config.speedrun.is_none() {
        return (0, 0);
    }
    let mut ok = 0;
    let mut failed = 0;
    let Ok(owners) = std::fs::read_dir(config.repositories()) else {
        return (0, 0);
    };
    for owner in owners.flatten() {
        let Ok(entries) = std::fs::read_dir(owner.path()) else {
            continue;
        };
        let mut gits = std::collections::BTreeSet::new();
        let mut stores = std::collections::BTreeSet::new();
        for e in entries.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            if let Some(base) = name.strip_suffix(".git") {
                gits.insert(base.to_string());
            } else if let Some(base) = name.strip_suffix(".speedrun") {
                stores.insert(base.to_string());
            }
        }
        for base in gits.union(&stores) {
            let git_dir = owner.path().join(format!("{base}.git"));
            let result = if gits.contains(base) {
                import(config, &git_dir)
            } else {
                export(config, &git_dir)
            };
            match result {
                Ok(line) => {
                    tracing::debug!(repo = %git_dir.display(), "{line}");
                    ok += 1;
                }
                Err(e) => {
                    tracing::error!(repo = %git_dir.display(), error = %e, "speedrun store out of step");
                    failed += 1;
                }
            }
        }
    }
    (ok, failed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_store_sits_beside_its_repository() {
        assert_eq!(
            store_of(Path::new("/r/matus/notes.git")),
            Path::new("/r/matus/notes.speedrun")
        );
        assert_eq!(
            store_of(Path::new("/r/matus/notes.wiki.git")),
            Path::new("/r/matus/notes.wiki.speedrun")
        );
    }
}
