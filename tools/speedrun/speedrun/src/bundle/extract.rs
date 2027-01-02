//! Writing a bundle's files out.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use super::store::BundleStore;
use crate::error::{Fail, Result};
use crate::prelude::*;
use crate::repo::Repo;

impl Repo {
    /// Write the files of the bundle `file` into `dir`, and nothing else.
    pub(super) fn unbundle(file: &Path, dir: &Path) -> Result<()> {
        if fs::read_dir(dir).is_ok_and(|mut entries| entries.next().is_some()) {
            let why = format!("destination {} is not empty", dir.display());
            return Err(Fail::new("speedrun::destination-exists", why));
        }
        let mut store = BundleStore::open(file)?;
        let tree = store.root();
        let files = store.flatten_root(&tree)?;
        fs::create_dir_all(dir)?;
        // Only the checkout's path checks and file writer are used: the
        // folder gets no `.speedrun`.
        let target = Repo::build()
            .root(dir.to_path_buf())
            .main_root(dir.to_path_buf())
            .common(dir.join(".speedrun"))
            .workspace("main".to_string())
            .is_main(true)
            .done();
        let mut checked = BTreeSet::new();
        for (path, (mode, blob)) in &files {
            target.real_dirs_to(path, &mut checked)?;
            target.write_checkout_file(&mut store, path, *mode, *blob, None)?;
        }
        out!("wrote {} file(s) into {}", files.len(), dir.display());
        Ok(())
    }
}
