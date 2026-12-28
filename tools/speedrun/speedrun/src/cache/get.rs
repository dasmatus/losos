//! `cache get`: an artifact back out of the store.

use crate::prelude::*;
use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use speedrun_core::hash::ObjectId;

use crate::error::{Fail, Result};
use crate::repo::{FsStore, Repo};

impl Repo {
    pub(crate) fn cache_get(
        &self,
        store: &mut FsStore,
        name: &str,
        key_material: Option<&str>,
        latest: bool,
        dest: &Path,
    ) -> Result<()> {
        name.check_name()?;
        let dir = self.cache_ref_dir(name);
        let key = if latest {
            let mut best: Option<(SystemTime, String)> = None;
            if let Ok(rd) = fs::read_dir(&dir) {
                for e in rd.flatten() {
                    let mtime = e
                        .metadata()
                        .and_then(|m| m.modified())
                        .unwrap_or(UNIX_EPOCH);
                    let cand = e.file_name().to_string_lossy().into_owned();
                    if best.as_ref().is_none_or(|(t, _)| mtime >= *t) {
                        best = Some((mtime, cand));
                    }
                }
            }
            match best {
                Some((_, k)) => k,
                None => {
                    return Err(Fail::new(
                        "speedrun::cache-miss",
                        format!("no cached artifact named {name:?}"),
                    ))
                }
            }
        } else {
            let material = key_material.ok_or_else(|| {
                Fail::new("speedrun::cache-get", "pass --key or --latest")
                    .help("`speedrun cache get NAME --key <material> DEST` or `--latest`")
            })?;
            material.key_id()
        };
        let tree_text = fs::read_to_string(dir.join(&key)).map_err(|_| {
            Fail::new(
                "speedrun::cache-miss",
                format!("no cached artifact {name:?} for the given key"),
            )
            .help("store it first with `speedrun cache put`, or check the key material")
        })?;
        let tree = ObjectId::from_hex(tree_text.trim())?;
        fs::create_dir_all(dest)?;
        let view = Repo::build()
            .root(dest.to_path_buf())
            .main_root(self.main_root().clone())
            .common(self.common().clone())
            .workspace("cache-get".to_string())
            .is_main(false)
            .done();
        view.checkout_tree_ex(store, tree, None, false, 1, None)?;
        out!("restored {name} {} into {}", &key[..12], dest.display());
        Ok(())
    }
}
