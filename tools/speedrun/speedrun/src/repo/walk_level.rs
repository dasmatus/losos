//! One directory of the walk, and a file's stat as the cache keeps it.

use super::{Held, NameSet, SkippedDir, WalkCtx, WalkEntry, Walked};
use crate::error::Result;
use speedrun_core::object::Mode;
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::PathBuf;
use std::time::UNIX_EPOCH;

pub(crate) trait WalkLevel {
    /// One directory: its files and held paths go into `out`, and the
    /// subdirectories to descend come back.
    fn collect_level(
        &self,
        prefix: &str,
        ctx: &WalkCtx,
        out: &mut Walked,
    ) -> Result<Vec<(String, PathBuf)>>;
}

impl WalkLevel for std::path::Path {
    fn collect_level(
        &self,
        prefix: &str,
        ctx: &WalkCtx,
        out: &mut Walked,
    ) -> Result<Vec<(String, PathBuf)>> {
        let mut subdirs: Vec<(String, PathBuf)> = Vec::new();
        for entry in fs::read_dir(self)?.flatten() {
            let file_name = entry.file_name();
            let name = file_name.to_string_lossy();
            if prefix.is_empty() && (name == ".speedrun" || name == ".workspaces") {
                continue;
            }
            let ft = entry.file_type()?;
            let skipped_dir = ft.is_dir() && SkippedDir::contains(&name);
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
                    .and_then(|md| md.stat_of(link).ok())
                    .map(|(size, mtime, mode)| (size, mtime, mode, link))
            };
            if skipped_dir || ctx.patterns().matches(&rel) {
                if ft.is_dir() || ft.is_file() || link {
                    let stat = if ft.is_dir() { None } else { stat_now() };
                    out.held_mut().push(
                        Held::build()
                            .rel(rel)
                            .abs(entry.path())
                            .dir(ft.is_dir())
                            .stat(stat)
                            .done(),
                    );
                }
                continue;
            }
            if ft.is_dir() {
                if ctx.track_gitlinks() && entry.path().join(".git").exists() {
                    // A nested repository (a submodule checkout): its
                    // files are not ours to flatten into this tree.
                    // Record the path; ensure_snapshot reattaches the
                    // head tree's gitlink entry for it.
                    out.gitlinks_mut().push(rel);
                    continue;
                }
                subdirs.push((rel, entry.path()));
            } else if ft.is_file() || link {
                out.files_mut().push(WalkEntry::new(rel, stat_now()));
            }
        }
        Ok(subdirs)
    }
}

pub(crate) trait StatOf {
    fn stat_of(&self, is_link: bool) -> Result<(u64, i128, Mode)>;
}

impl StatOf for std::fs::Metadata {
    fn stat_of(&self, is_link: bool) -> Result<(u64, i128, Mode)> {
        let mtime_ns: i128 = match self.modified() {
            Ok(t) => match t.duration_since(UNIX_EPOCH) {
                Ok(d) => d.as_nanos().cast_signed(),
                Err(e) => -(e.duration().as_nanos().cast_signed()),
            },
            Err(_) => 0,
        };
        if is_link {
            // lstat st_size of a symlink is its target's byte length:
            // no read_link syscall needed just to measure it.
            return Ok((self.len(), mtime_ns, Mode::Symlink));
        }
        let mode = if self.mode() & 0o111 != 0 {
            Mode::Exec
        } else {
            Mode::File
        };
        Ok((self.len(), mtime_ns, mode))
    }
}
