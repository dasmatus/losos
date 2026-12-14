//! One directory of the walk, and a file's stat as the cache keeps it.

use super::*;
use crate::error::Result;
use speedrun_core::object::{MODE_EXEC, MODE_FILE, MODE_SYMLINK};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

/// One directory: its files and held paths go into `out`, and the
/// subdirectories to descend come back.
pub(crate) fn collect_level(
    dir: &Path,
    prefix: &str,
    ctx: &WalkCtx,
    out: &mut Walked,
) -> Result<Vec<(String, PathBuf)>> {
    let mut subdirs: Vec<(String, PathBuf)> = Vec::new();
    for entry in fs::read_dir(dir)?.flatten() {
        let file_name = entry.file_name();
        let name = file_name.to_string_lossy();
        if prefix.is_empty() && (name == ".speedrun" || name == ".workspaces") {
            continue;
        }
        let ft = entry.file_type()?;
        let skipped_dir = ft.is_dir() && SKIP_DIRS_ANYWHERE.iter().any(|n| *n == name);
        if prefix.is_empty() && name == "result" && ft.is_symlink() {
            // The nix build result symlink at a repo root: a build
            // artefact, never source. A regular file or dir named
            // result is kept. file_type comes from getdents, free.
            continue;
        }
        let rel = if prefix.is_empty() {
            name.into_owned()
        } else {
            let mut rel = String::with_capacity(prefix.len() + 1 + name.len());
            rel.push_str(prefix);
            rel.push('/');
            rel.push_str(&name);
            rel
        };
        let link = ft.is_symlink();
        let stat_now = || {
            entry
                .metadata()
                .ok()
                .and_then(|md| stat_of(&md, link).ok())
                .map(|(size, mtime, mode)| (size, mtime, mode, link))
        };
        if skipped_dir || ctx.patterns.matches(&rel) {
            if ft.is_dir() || ft.is_file() || link {
                let stat = if ft.is_dir() { None } else { stat_now() };
                out.held.push(Held {
                    rel,
                    abs: entry.path(),
                    dir: ft.is_dir(),
                    stat,
                });
            }
            continue;
        }
        if ft.is_dir() {
            if ctx.track_gitlinks && entry.path().join(".git").exists() {
                // A nested repository (a submodule checkout): its
                // files are not ours to flatten into this tree.
                // Record the path; ensure_snapshot reattaches the
                // head tree's gitlink entry for it.
                out.gitlinks.push(rel);
                continue;
            }
            subdirs.push((rel, entry.path()));
        } else if ft.is_file() || link {
            out.files.push(WalkEntry {
                rel,
                abs: entry.path(),
                stat: stat_now(),
            });
        }
    }
    Ok(subdirs)
}

pub(crate) fn stat_of(md: &fs::Metadata, is_link: bool) -> Result<(u64, i128, u32)> {
    let mtime_ns: i128 = match md.modified() {
        Ok(t) => match t.duration_since(UNIX_EPOCH) {
            Ok(d) => d.as_nanos() as i128,
            Err(e) => -(e.duration().as_nanos() as i128),
        },
        Err(_) => 0,
    };
    if is_link {
        // lstat st_size of a symlink is its target's byte length:
        // no read_link syscall needed just to measure it.
        return Ok((md.len(), mtime_ns, MODE_SYMLINK));
    }
    #[allow(unused_imports)]
    use std::os::unix::fs::MetadataExt;
    let mode = if md.mode() & 0o111 != 0 {
        MODE_EXEC
    } else {
        MODE_FILE
    };
    Ok((md.len(), mtime_ns, mode))
}
