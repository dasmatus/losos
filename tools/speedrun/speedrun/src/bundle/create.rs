//! Writing a bundle.

use std::collections::BTreeSet;
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::Path;

use speedrun_core::tree::FileMap;

use crate::error::{Fail, Result};
use crate::http::Pack;
use crate::prelude::*;
use crate::repo::FsStore;

/// The store a bundle is put together in, removed with this value.
struct Workshop<'path>(&'path Path);

impl Drop for Workshop<'_> {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(self.0);
    }
}

impl super::BundleCmd {
    /// Write every file below `dir` to `file`, ignored ones too. Only what a
    /// version control keeps of its own at the top is left out.
    pub(super) fn create(dir: &Path, file: &Path) -> Result<()> {
        let mut beside = file.as_os_str().to_owned();
        beside.push(".objects");
        let beside = Path::new(&beside);
        fs::create_dir(beside)?;
        let workshop = Workshop(beside);
        beside.init_common()?;
        let mut store = FsStore::new_known_empty(beside);

        let mut files = FileMap::new();
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let name = entry.file_name();
            if name == ".git" || name == ".speedrun" {
                continue;
            }
            store.collect_path(&name.to_string_lossy(), &entry.path(), &mut files)?;
        }
        if files.is_empty() {
            let why = format!("there are no files in {}", dir.display());
            return Err(Fail::new("speedrun::bundle", why));
        }
        let tree = store.build_tree(&files)?;
        let plan = store.plan_transfer(tree, &BTreeSet::new())?;
        let mut out = BufWriter::with_capacity(1 << 16, File::create(file)?);
        let bytes = Pack::write(&store, &plan, &mut out)?;
        out.flush()?;
        drop(workshop);
        out!(
            "bundled {} file(s), {bytes} byte(s) into {}",
            files.len(),
            file.display()
        );
        Ok(())
    }
}
