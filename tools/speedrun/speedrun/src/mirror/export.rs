//! Making a git repository match the store.

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write;
use std::path::Path;

use crate::error::{Area, Result};
use crate::repo::FsStore;

use super::catfile::{Batch, CatFile};
use super::exporter::Exporter;
use super::gitdir::GitDir;
use super::head::Head;
use super::maps::Maps;
use super::pack::PackWriter;
use super::refs::StoreRefs;
use super::sha::GitSha;
use super::workspaces::Workspaces;
use super::{Lock, Mirror, Report};

impl Mirror<'_> {
    /// Write every object git lacks (one pack), then set its refs and
    /// HEAD to the store's. A missing `git_dir` is created bare.
    pub(crate) fn export(&self, git_dir: &Path) -> Result<Report> {
        if !self.common.join("objects").is_dir() {
            let what = format!("{} is not a speedrun store", self.common.display());
            return Err(Area::Mirror.fail(what));
        }
        let lock = self.lock()?;
        // What git took since the last import comes in first, so an
        // export never moves a git ref back.
        if GitDir(git_dir).exists() {
            self.import_locked(&lock, git_dir)?;
        }
        self.export_locked(&lock, git_dir)
    }

    /// [`Mirror::export`] for a caller that holds the lock.
    pub(crate) fn export_locked(&self, _held: &Lock, git_dir: &Path) -> Result<Report> {
        Workspaces::new(self.common).fold()?;
        let git = GitDir(git_dir);
        if !git.exists() {
            git.init_bare()?;
        }
        let mut exporter = Exporter {
            store: FsStore::new(self.common),
            maps: Maps::new(self.common),
            check: CatFile::start(&git, Batch::KindOnly)?,
            pack: PackWriter::new(&git)?,
            written: HashMap::new(),
        };
        let mut shas = BTreeMap::new();
        for (name, id) in StoreRefs::new(self.common).all()? {
            shas.insert(name, exporter.export(id)?);
        }
        let head = Head::read(self.common);
        let detached = match &head {
            Some(Head::Detached(id)) => Some(exporter.export(*id)?),
            _ => None,
        };
        let Exporter { pack, check, .. } = exporter;
        drop(check);
        let objects = pack.finish(&git)?;
        let changed = Self::move_git_refs(&git, &shas)?;
        if let Some(head) = &head {
            git.point_head(head, detached)?;
        }
        Ok(Report {
            refs: shas.len(),
            objects,
            refs_changed: changed,
        })
    }

    /// Set git's refs to `shas` in one transaction, so a reader never
    /// sees half an export; returns how many changed.
    fn move_git_refs(git: &GitDir, shas: &BTreeMap<String, GitSha>) -> Result<usize> {
        let have: BTreeMap<String, GitSha> = git.refs()?.unwrap_or_default().into_iter().collect();
        let mut script = String::new();
        let mut changed = 0;
        for (name, sha) in shas.iter().filter(|(n, s)| have.get(*n) != Some(*s)) {
            let _ = writeln!(script, "update {name} {sha}");
            changed += 1;
        }
        for name in have.keys().filter(|n| !shas.contains_key(*n)) {
            let _ = writeln!(script, "delete {name}");
            changed += 1;
        }
        if !script.is_empty() {
            git.update_refs(&script)?;
        }
        Ok(changed)
    }
}
