//! Every folder of a session, and which paths belong to them.

use alloc::vec::Vec;

use crate::{Broken, FilePath, Root, Sort};

/// The folders that are kept in step, all below the home folder. Paths
/// outside of them are refused on both sides.
#[derive(Debug, Clone)]
pub struct Roots {
    home: FilePath,
    roots: Vec<Root>,
}

/// A path as one of the folders sees it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Located {
    root: usize,
    inside: Vec<u8>,
}

impl Located {
    /// Which folder, in the order they were added.
    #[must_use]
    pub fn root(&self) -> usize {
        self.root
    }

    /// The path in that folder.
    #[must_use]
    pub fn inside(&self) -> &[u8] {
        &self.inside
    }
}

impl Roots {
    /// No folder yet.
    #[must_use]
    pub fn new(home: FilePath) -> Self {
        Self {
            home,
            roots: Vec::new(),
        }
    }

    /// The home folder.
    #[must_use]
    pub fn home(&self) -> &FilePath {
        &self.home
    }

    /// Whether `folder` is already kept in step by another one's rules.
    #[must_use]
    pub fn covers(&self, folder: &FilePath) -> bool {
        self.roots.iter().any(|root| {
            root.path() == folder
                || root
                    .path()
                    .within(folder)
                    .is_some_and(|inside| !root.skips(inside, true))
        })
    }

    /// Add a folder and say its number.
    ///
    /// # Errors
    /// It is not below the home folder. The home folder itself is not
    /// shared: it holds more than any one agent should change.
    pub fn add(&mut self, root: Root) -> Result<usize, Broken> {
        if self.home.within(root.path()).is_none() {
            return Err(Broken::Folder(root.path().shown()));
        }
        self.roots.push(root);
        Ok(self.roots.len() - 1)
    }

    /// The folders.
    pub fn each(&self) -> impl Iterator<Item = &Root> {
        self.roots.iter()
    }

    /// The folder with this number.
    #[must_use]
    pub fn get(&self, number: usize) -> Option<&Root> {
        self.roots.get(number)
    }

    /// Which folder `path` is in, the innermost when they lie in each other.
    ///
    /// # Errors
    /// None: the path is refused.
    pub fn locate(&self, path: &FilePath) -> Result<Located, Broken> {
        self.roots
            .iter()
            .enumerate()
            .filter_map(|(root, one)| {
                let inside = match one.sort() {
                    Sort::File if one.path() == path => Some(path.name()),
                    Sort::File => None,
                    Sort::Project | Sort::Git | Sort::Agent => one.path().within(path),
                }?;
                Some((one.path().bytes().len(), root, inside.to_vec()))
            })
            .max()
            .map(|(_, root, inside)| Located { root, inside })
            .ok_or_else(|| Broken::Outside(path.shown()))
    }

    /// Whether `path` is left out of step. A folder that is one of the
    /// session's own is left out of the one around it.
    #[must_use]
    pub fn skips(&self, path: &FilePath, folder: bool) -> bool {
        let own = self
            .roots
            .iter()
            .any(|root| root.sort() != Sort::File && root.path() == path);
        own || self.locate(path).map_or(true, |found| {
            self.roots[found.root].skips(&found.inside, folder)
        })
    }
}
