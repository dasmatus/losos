//! What is kept between passes: which folder, and what both sides agreed
//! on. Losing it loses no file: the next pass compares contents instead.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::{Path as File, PathBuf};

use serde::{Deserialize, Serialize};

use super::tree::{Agreed, There, Tree};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(
    get(url, user, folder, cloud, etag, agreed, others, left),
    edit(cloud, etag, agreed),
    with(url, user, folder, others, left),
    take(folder)
)]
pub(super) struct Base {
    url: String,
    user: String,
    folder: PathBuf,
    /// Which cloud it was: a box that was reset is another one.
    cloud: String,
    /// The top folder's `ETag`, while everything below it was agreed on.
    etag: String,
    agreed: Tree<Agreed>,
    /// Where the files of the box's other accounts are, by login.
    #[serde(default)]
    others: BTreeMap<String, PathBuf>,
    /// The folders that were synced before those, and whose files they have.
    #[serde(default)]
    left: BTreeMap<PathBuf, String>,
    /// The folders this pass did not finish.
    #[serde(skip)]
    doubted: BTreeSet<String>,
}

impl Base {
    pub(super) fn file(state: &File) -> PathBuf {
        state.join("base.json")
    }

    /// The record in `state`; none, or one nobody can read, is an empty one.
    pub(super) fn load(state: &File) -> Base {
        fs::read(Base::file(state))
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    pub(super) fn save(&self, state: &File) -> io::Result<()> {
        Base::put(&Base::file(state), &serde_json::to_vec(self)?)
    }

    /// Write the whole file beside `file` and move it there.
    pub(super) fn put(file: &File, bytes: &[u8]) -> io::Result<()> {
        if let Some(folder) = file.parent() {
            fs::create_dir_all(folder)?;
        }
        let new = file.with_extension("new");
        fs::write(&new, bytes)?;
        fs::rename(new, file)
    }

    /// Record `agreed` for `path`; a folder this pass did not finish is
    /// listed again by the next.
    pub(super) fn agree(&mut self, path: &str, mut agreed: Agreed) {
        if self.doubted.contains(path) {
            agreed.etag_mut().clear();
        }
        self.agreed.insert(path.to_string(), agreed);
    }

    pub(super) fn forget(&mut self, path: &str) {
        self.agreed.remove(path);
    }

    /// Put what was agreed below `folder` into `tree`, for a folder the box
    /// says has not changed.
    pub(super) fn under(&self, folder: &str, tree: &mut Tree<There>) {
        let below = self
            .agreed
            .iter()
            .filter(|(path, _)| folder.is_empty() || super::tree::Path::below(path, folder));
        for (path, agreed) in below {
            let there = There::default()
                .with_folder(agreed.folder())
                .with_etag(agreed.etag().clone())
                .with_size(agreed.stamp().size());
            tree.insert(path.clone(), there);
        }
    }

    /// Have the next pass list `path`'s folders again: something in them is
    /// not as the box has it.
    pub(super) fn doubt(&mut self, path: &str) {
        self.etag.clear();
        for parent in super::tree::Path::parents(path) {
            self.doubted.insert(parent.to_string());
            if let Some(agreed) = self.agreed.get_mut(parent) {
                agreed.etag_mut().clear();
            }
        }
    }
}
