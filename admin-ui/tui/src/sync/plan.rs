//! What to do with each path, decided from the three trees alone.

mod words;

use std::collections::BTreeSet;

use super::tree::{Agreed, Here, Path, There, Tree};

/// One thing to do, for the path it is about.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Step {
    /// Both have it and only the record lacks it.
    Agree(String),
    /// Neither has it any more.
    Forget(String),
    FolderHere(String),
    FolderThere(String),
    Download(String),
    /// Send it, over the version with this `ETag` or as a new file.
    Upload(String, Option<String>),
    /// Both sides have their own: the same after all, or kept twice.
    Compare(String),
    DeleteHere(String),
    DeleteThere(String),
    FolderGoneHere(String),
    FolderGoneThere(String),
}

/// The three trees of a pass.
#[derive(losos_fields::Fields)]
#[fields(build)]
pub(super) struct Sides<'a> {
    here: &'a Tree<Here>,
    there: &'a Tree<There>,
    base: &'a Tree<Agreed>,
}

impl Sides<'_> {
    /// The steps, in the order they are safe in: folders before what goes
    /// into them, all copying before any deleting, and the deepest first
    /// when folders go. That a folder is as the box has it is recorded last:
    /// a pass that stops early must have it listed again.
    pub(super) fn steps(&self) -> Vec<Step> {
        let paths: BTreeSet<&String> = self
            .here
            .keys()
            .chain(self.there.keys())
            .chain(self.base.keys())
            .collect();
        let steps: Vec<Step> = paths
            .into_iter()
            .filter(|path| !self.left_alone(path))
            .filter_map(|path| self.step(path))
            .collect();
        let steps = Sides::keep_needed_folders(steps);
        let (whole, steps): (Vec<_>, Vec<_>) = steps.into_iter().partition(|step| match step {
            Step::Agree(path) => matches!(self.here.get(path), Some(Here::Folder)),
            _ => false,
        });
        let (mut gone, kept): (Vec<_>, Vec<_>) = steps
            .into_iter()
            .partition(|step| matches!(step, Step::FolderGoneHere(_) | Step::FolderGoneThere(_)));
        gone.reverse();
        let (deleted, mut ordered): (Vec<_>, Vec<_>) = kept
            .into_iter()
            .partition(|step| matches!(step, Step::DeleteHere(_) | Step::DeleteThere(_)));
        ordered.extend(deleted);
        ordered.extend(gone);
        ordered.extend(whole);
        ordered
    }

    /// A link here, or a path below one.
    fn left_alone(&self, path: &str) -> bool {
        std::iter::once(path)
            .chain(Path::parents(path))
            .any(|at| matches!(self.here.get(at), Some(Here::Other)))
    }

    fn step(&self, path: &str) -> Option<Step> {
        let own = path.to_string();
        let base = self.base.get(path);
        match (self.here.get(path), self.there.get(path)) {
            (Some(Here::Other), _) => None,
            (None, None) => base.map(|_| Step::Forget(own)),
            (Some(Here::Folder), Some(there)) if there.folder() => base
                .is_none_or(|agreed| *agreed.etag() != *there.etag())
                .then_some(Step::Agree(own)),
            (Some(Here::Folder), None) => Some(match base {
                Some(agreed) if agreed.folder() => Step::FolderGoneHere(own),
                _ => Step::FolderThere(own),
            }),
            (None, Some(there)) if there.folder() => Some(match base {
                Some(agreed) if agreed.folder() => Step::FolderGoneThere(own),
                _ => Step::FolderHere(own),
            }),
            (Some(Here::File(stamp)), Some(there)) if !there.folder() => {
                let agreed = base.filter(|agreed| !agreed.folder());
                let mine = agreed.is_none_or(|agreed| *agreed.stamp() != *stamp);
                let theirs = agreed.is_none_or(|agreed| *agreed.etag() != *there.etag());
                match (mine, theirs) {
                    (false, false) => None,
                    (true, false) => Some(Step::Upload(own, Some(there.etag().clone()))),
                    (false, true) => Some(Step::Download(own)),
                    (true, true) => Some(Step::Compare(own)),
                }
            }
            // A file on one side and a folder on the other.
            (Some(_), Some(_)) => Some(Step::Compare(own)),
            (Some(Here::File(stamp)), None) => Some(match base {
                Some(agreed) if !agreed.folder() && *agreed.stamp() == *stamp => {
                    Step::DeleteHere(own)
                }
                _ => Step::Upload(own, None),
            }),
            (None, Some(there)) => Some(match base {
                Some(agreed) if !agreed.folder() && *agreed.etag() == *there.etag() => {
                    Step::DeleteThere(own)
                }
                _ => Step::Download(own),
            }),
        }
    }

    /// A folder one side deleted comes back when the other side put
    /// something new into it.
    fn keep_needed_folders(steps: Vec<Step>) -> Vec<Step> {
        let mut sent = BTreeSet::new();
        let mut fetched = BTreeSet::new();
        for step in &steps {
            match step {
                Step::Upload(path, _) | Step::FolderThere(path) => {
                    sent.extend(Path::parents(path).map(str::to_string));
                }
                Step::Download(path) | Step::FolderHere(path) => {
                    fetched.extend(Path::parents(path).map(str::to_string));
                }
                _ => {}
            }
        }
        steps
            .into_iter()
            .map(|step| match step {
                Step::FolderGoneHere(path) if sent.contains(&path) => Step::FolderThere(path),
                Step::FolderGoneThere(path) if fetched.contains(&path) => Step::FolderHere(path),
                other => other,
            })
            .collect()
    }
}
