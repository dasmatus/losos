//! Making the store match a git repository.

use std::collections::BTreeMap;
use std::path::Path;

use crate::error::{Area, Result};
use crate::repo::FsStore;

use super::catfile::{Batch, CatFile};
use super::gitdir::{GitDir, GitHead};
use super::head::Head;
use super::importer::Importer;
use super::maps::Maps;
use super::refs::StoreRefs;
use super::workspaces::Workspaces;
use super::{Lock, Mirror, Report};

impl Mirror<'_> {
    /// Make the store's refs match `git_dir`, importing what is new.
    /// Safe after every push: known objects cost one lookup each.
    pub(crate) fn import(&self, git_dir: &Path) -> Result<Report> {
        self.init()?;
        let lock = self.lock()?;
        self.import_locked(&lock, git_dir)
    }

    /// [`Mirror::import`] for a caller that holds the lock.
    pub(crate) fn import_locked(&self, _held: &Lock, git_dir: &Path) -> Result<Report> {
        let git = GitDir::new(git_dir);
        let listed = git.refs()?.ok_or_else(|| {
            Area::Mirror.fail(format!("{} is not a git repository", git_dir.display()))
        })?;
        let mut importer = Importer::build()
            .store(FsStore::new(self.common))
            .maps(Maps::new(self.common))
            .cat(CatFile::start(&git, Batch::Contents)?)
            .objects(0)
            .done();
        let mut refs = BTreeMap::new();
        for (name, sha) in listed.into_iter().filter(|(n, _)| StoreRefs::valid(n)) {
            refs.insert(name, importer.resolve(sha)?);
        }
        let head = match git.head()? {
            Some(GitHead::Branch(name)) => Head::Branch(name),
            Some(GitHead::Detached(sha)) => Head::Detached(importer.resolve(sha)?),
            None => Head::Branch("refs/heads/main".to_string()),
        };
        let changed = StoreRefs::new(self.common).replace_all(&refs)?;
        head.write(self.common)?;
        Workspaces::new(self.common).derive(&refs)?;
        Ok(Report {
            refs: refs.len(),
            objects: importer.objects(),
            refs_changed: changed,
        })
    }
}
