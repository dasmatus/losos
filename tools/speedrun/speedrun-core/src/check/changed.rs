//! The change set, with its extensions and file names worked out once.

use alloc::{collections::BTreeSet, string::String, string::ToString, vec::Vec};

#[derive(losos_fields::Fields)]
#[fields(get(paths))]
pub(crate) struct Changed<'a> {
    paths: &'a [String],
    exts: BTreeSet<String>,
    names: BTreeSet<String>,
}

impl<'a> Changed<'a> {
    pub(crate) fn new(paths: &'a [String]) -> Self {
        let mut exts = BTreeSet::new();
        let mut names = BTreeSet::new();
        for p in paths {
            let name = p.rsplit('/').next().unwrap_or(p);
            if let Some((_, ext)) = name.rsplit_once('.') {
                if !ext.is_empty() && ext.len() <= 10 {
                    exts.insert(ext.to_lowercase());
                }
            }
            names.insert(name.to_string());
        }
        Self { paths, exts, names }
    }

    /// Does any changed file have one of these extensions?
    pub(crate) fn any_ext<E: AsRef<str>>(&self, exts: &[E]) -> bool {
        self.exts
            .iter()
            .any(|e| exts.iter().any(|x| x.as_ref() == e))
    }

    /// Did a file with this name change, in any folder?
    pub(crate) fn named(&self, name: &str) -> bool {
        self.names.contains(name)
    }

    /// The changed files with one of these extensions.
    pub(crate) fn with_ext<E: AsRef<str>>(&self, exts: &[E]) -> Vec<String> {
        self.paths
            .iter()
            .filter(|p| {
                p.rsplit('/').next().is_some_and(|name| {
                    name.rsplit_once('.').is_some_and(|(_, e)| {
                        exts.iter().any(|x| e.eq_ignore_ascii_case(x.as_ref()))
                    })
                })
            })
            .cloned()
            .collect()
    }
}
