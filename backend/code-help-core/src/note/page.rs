//! The pages of a vault or a wiki.

use alloc::{string::String, vec::Vec};

use super::names::Names;

/// A page a link can lead to.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, new)]
pub struct Page {
    /// From the folder all pages are in, as `Garden/Compost.md`.
    path: String,
    aliases: Vec<String>,
}

impl Page {
    /// The page a link names: by its path, its name or an alias.
    #[must_use]
    pub fn named<'a>(pages: &'a [Page], target: &str) -> Option<&'a Page> {
        Names::find(pages, target)
    }
}
