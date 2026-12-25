//! One look at everything on the box.

use std::collections::BTreeSet;

use percent_encoding::percent_decode_str;

use super::Remote;
use crate::problem::Result;
use crate::sync::base::Base;
use crate::sync::names::Name;
use crate::sync::tree::{There, Tree};

/// The whole of the box's side, as one look found it.
#[derive(Debug, Default, losos_fields::Fields)]
#[fields(get, edit(etag), take(etag, cloud))]
pub(in crate::sync) struct Seen {
    tree: Tree<There>,
    /// The top folder's `ETag`.
    etag: String,
    /// Which cloud this is.
    cloud: String,
    /// Names this computer cannot hold.
    unfit: Vec<String>,
}

impl Remote {
    /// Everything on the box. A folder whose `ETag` is still the one of
    /// `base` is not asked for again: the box changes it whenever anything
    /// below it changes.
    pub(in crate::sync) fn look(&self, base: &Base) -> Result<Seen> {
        let mut seen = Seen::default();
        let mut waiting = vec![String::new()];
        while let Some(folder) = waiting.pop() {
            let mut listed = self.list(&folder, "1")?.into_iter();
            if folder.is_empty() {
                let top = listed.next().unwrap_or_default();
                seen.etag.clone_from(top.there().etag());
                // The number of the folder, then the name of the cloud.
                seen.cloud = top.into_id();
                if !seen.etag.is_empty() && seen.etag == *base.etag() && seen.cloud == *base.cloud()
                {
                    base.under("", &mut seen.tree);
                    return Ok(seen);
                }
            } else {
                listed.next();
            }
            let mut taken = BTreeSet::new();
            for entry in listed {
                let Some(name) = Remote::name(entry.href()) else {
                    continue;
                };
                let path = if folder.is_empty() {
                    name.clone()
                } else {
                    format!("{folder}/{name}")
                };
                // Windows and macOS hold one of two names that differ in case.
                let folds = cfg!(any(windows, target_os = "macos", target_os = "ios"));
                if !Name::fits(&name) || (folds && !taken.insert(name.to_lowercase())) {
                    seen.unfit.push(path);
                    continue;
                }
                let known = base.agreed().get(&path).filter(|agreed| agreed.folder());
                if entry.there().folder() {
                    let same = known.is_some_and(|agreed| {
                        !agreed.etag().is_empty() && *agreed.etag() == *entry.there().etag()
                    });
                    if same && seen.cloud == *base.cloud() {
                        base.under(&path, &mut seen.tree);
                    } else {
                        waiting.push(path.clone());
                    }
                }
                seen.tree.insert(path, entry.into_there());
            }
        }
        Ok(seen)
    }

    /// The last part of `href`, decoded.
    fn name(href: &str) -> Option<String> {
        let last = href.trim_end_matches('/').rsplit('/').next()?;
        let name = percent_decode_str(last).decode_utf8().ok()?;
        Some(name.into_owned())
    }
}
