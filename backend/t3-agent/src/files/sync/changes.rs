//! What changed on this side since both ends last agreed.

use std::cmp::Reverse;
use std::collections::BTreeSet;

use losos_t3_core::{FilePath, Manifest, Order};

use super::Sync;
use crate::files::watch::Change;

impl Sync {
    /// Every path that may have changed up to now, in the order to send it.
    /// Empty, at next to no cost, when nothing did.
    ///
    /// # Errors
    /// The kernel cannot be asked.
    pub(crate) fn changes(&mut self) -> anyhow::Result<Vec<FilePath>> {
        let Some(events) = self.watch.read()? else {
            return self.rescan();
        };
        let mut paths = BTreeSet::new();
        for (path, change) in events {
            if self.is_new_tag(&path) {
                continue;
            }
            match change {
                Change::FolderCame if !self.skips(&path, true) => {
                    let mut found = Manifest::default();
                    self.enter(&path, &mut found);
                    paths.extend(found.each().map(|(path, _)| path.clone()));
                    paths.extend(self.known.below(&path));
                }
                Change::FolderCame => continue,
                Change::FolderLeft => {
                    self.watch.remove(&path);
                    self.tagged.remove(&path);
                    paths.extend(self.known.below(&path));
                }
                Change::Touched => {}
            }
            paths.insert(path);
        }
        Ok(self.order(paths))
    }

    /// The same by reading every folder anew, for when nobody can say what
    /// happened, and for the last look at the end.
    ///
    /// # Errors
    /// A folder of the session cannot be read.
    pub(crate) fn rescan(&mut self) -> anyhow::Result<Vec<FilePath>> {
        self.watch = self.watch.afresh()?;
        self.tagged.clear();
        let mut paths = BTreeSet::new();
        for number in 0..self.roots.each().count() {
            let found = self.scan(number)?;
            paths.extend(found.each().map(|(path, _)| path.clone()));
        }
        paths.extend(self.known.paths().cloned());
        Ok(self.order(paths))
    }

    /// A folder says it is a cache only after it was made.
    fn is_new_tag(&mut self, path: &FilePath) -> bool {
        let folder = path
            .parent()
            .filter(|folder| path.name() == b"CACHEDIR.TAG" && self.roots.locate(folder).is_ok());
        if let Some(folder) = &folder {
            self.leave_out(folder);
        }
        folder.is_some()
    }

    fn order(&self, paths: BTreeSet<FilePath>) -> Vec<FilePath> {
        // Files and links that stand where something else may have been.
        let mut taken = BTreeSet::new();
        let mut sorted = Vec::new();
        for path in paths {
            // One that cannot be read is not one that is gone.
            let Ok(here) = self.here(&path) else {
                continue;
            };
            let known = self.known.get(&path);
            let folder = here
                .as_ref()
                .or(known.map(crate::files::known::Record::stamp));
            let folder = folder.is_some_and(losos_t3_core::Stamp::is_folder);
            if self.skips(&path, folder) {
                continue;
            }
            let same = known.map(crate::files::known::Record::stamp) == here.as_ref();
            if same && !known.is_some_and(crate::files::known::Record::is_hot) {
                continue;
            }
            let order = match &here {
                Some(stamp) => Order::present(&path, stamp.is_folder()),
                None if Self::is_below(&taken, &path) => Order::Cleared,
                None => Order::Gone,
            };
            if here.is_some() && !folder {
                taken.insert(path.clone());
            }
            sorted.push((order, path));
        }
        // What is in a folder goes before the folder, and comes after it.
        sorted.sort_by_cached_key(|(order, path)| match order {
            Order::Cleared | Order::Gone => (*order, Some(Reverse(path.clone())), None),
            _ => (*order, None, Some(path.clone())),
        });
        sorted.into_iter().map(|(_, path)| path).collect()
    }

    fn is_below(taken: &BTreeSet<FilePath>, path: &FilePath) -> bool {
        let mut above = path.parent();
        while let Some(folder) = above {
            if taken.contains(&folder) {
                return true;
            }
            above = folder.parent();
        }
        false
    }
}
