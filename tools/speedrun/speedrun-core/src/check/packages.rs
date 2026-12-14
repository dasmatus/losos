//! Which package each changed file belongs to, by the nearest
//! folder holding a manifest.

use alloc::{
    collections::{BTreeMap, BTreeSet},
    string::{String, ToString},
    vec::Vec,
};

use super::changed::Changed;
use super::RepoSignals;

/// Changed files by package folder; `None` holds both the root
/// package's files and files under no manifest (callers that must
/// tell them apart check the manifest folders).
pub(crate) type Groups = BTreeMap<Option<String>, Vec<String>>;

/// The folders holding `manifest`, and the changed files with one of
/// `exts` grouped by package. With no such file, each changed
/// manifest names its own package.
pub(crate) fn packages(
    signals: &RepoSignals,
    changed: &Changed<'_>,
    manifest: &str,
    exts: &[&str],
) -> (BTreeSet<String>, Groups) {
    let dirs = manifest_dirs(signals, manifest);
    let mut groups: Groups = BTreeMap::new();
    for f in changed.with_ext(exts) {
        let group = nearest_dir(&f, &dirs).filter(|d| !d.is_empty());
        groups.entry(group).or_default().push(f);
    }
    if groups.is_empty() {
        for p in changed.paths.iter().filter(|p| p.ends_with(manifest)) {
            let dir = p.rsplit_once('/').map(|(d, _)| d.to_string());
            groups.entry(dir).or_default();
        }
    }
    (dirs, groups)
}

/// Folders (relative, `""` = root) holding manifest `name`.
fn manifest_dirs(signals: &RepoSignals, name: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for m in &signals.manifests {
        if m == name {
            out.insert(String::new());
        } else if let Some(dir) = m.strip_suffix(&alloc::format!("/{name}")) {
            out.insert(dir.to_string());
        }
    }
    out
}

/// The longest ancestor folder of `path` (including the root) in
/// `dirs`; `None` when none is.
fn nearest_dir(path: &str, dirs: &BTreeSet<String>) -> Option<String> {
    if dirs.is_empty() {
        return None;
    }
    let mut parts: Vec<&str> = path.split('/').collect();
    parts.pop(); // the file name itself
    for end in (0..=parts.len()).rev() {
        let cand = parts[..end].join("/");
        if dirs.contains(&cand) {
            return Some(cand);
        }
    }
    None
}
