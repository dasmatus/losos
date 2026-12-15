//! Every git ref, by full name, under the store's `refs/git`.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use speedrun_core::hash::ObjectId;

use crate::error::{Area, Result};
use crate::repo::write_ref;

pub(super) struct StoreRefs {
    base: PathBuf,
}

impl StoreRefs {
    pub(super) fn new(common: &Path) -> StoreRefs {
        StoreRefs {
            base: common.join("refs/git"),
        }
    }

    /// A name git would take and that stays inside `refs/git`.
    pub(super) fn valid(name: &str) -> bool {
        name.starts_with("refs/")
            && !name
                .split('/')
                .any(|p| p.is_empty() || p == "." || p == "..")
            && !name.contains(".tmp")
    }

    pub(super) fn all(&self) -> Result<BTreeMap<String, ObjectId>> {
        let mut out = BTreeMap::new();
        let mut stack = vec![self.base.clone()];
        while let Some(dir) = stack.pop() {
            let Ok(entries) = fs::read_dir(&dir) else {
                continue;
            };
            for entry in entries {
                let path = entry?.path();
                if path.is_dir() {
                    stack.push(path);
                    continue;
                }
                let name = path
                    .strip_prefix(&self.base)
                    .map_err(|_| Area::Mirror.fail("ref outside refs/git"))?
                    .to_string_lossy()
                    .into_owned();
                if name.contains(".tmp") {
                    continue;
                }
                if let Ok(id) = ObjectId::from_hex(&fs::read_to_string(&path)?) {
                    out.insert(name, id);
                }
            }
        }
        Ok(out)
    }

    pub(super) fn set(&self, name: &str, id: ObjectId) -> Result<()> {
        let path = self.base.join(name);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        write_ref(&path, id)
    }

    /// Remove a ref and the directories it leaves empty.
    pub(super) fn remove(&self, name: &str) -> Result<()> {
        let path = self.base.join(name);
        if path.exists() {
            fs::remove_file(&path)?;
        }
        let mut dir = path.parent();
        while let Some(d) = dir.filter(|d| *d != self.base) {
            if fs::remove_dir(d).is_err() {
                break;
            }
            dir = d.parent();
        }
        Ok(())
    }

    /// Make the refs exactly `wanted`; returns how many changed.
    pub(super) fn replace_all(&self, wanted: &BTreeMap<String, ObjectId>) -> Result<usize> {
        let old = self.all()?;
        let mut changed = 0;
        for (name, id) in wanted {
            if old.get(name) != Some(id) {
                self.set(name, *id)?;
                changed += 1;
            }
        }
        for name in old.keys().filter(|n| !wanted.contains_key(*n)) {
            self.remove(name)?;
            changed += 1;
        }
        Ok(changed)
    }
}
