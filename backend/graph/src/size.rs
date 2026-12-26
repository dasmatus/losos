//! How large a document is once its fragments are written out, counted
//! before anything walks it. A few hundred bytes of fragments that spread
//! one another twice are millions of fields, and the validation would visit
//! every one of them.

use std::collections::HashMap;

use async_graphql::parser::types::{ExecutableDocument, Selection, SelectionSet};
use async_graphql::Name;

/// Counts a document, each fragment once.
pub(crate) struct Size<'doc> {
    document: &'doc ExecutableDocument,
    /// What each fragment comes to; `None` while it is being counted.
    fragments: HashMap<&'doc Name, Option<usize>>,
}

impl<'doc> Size<'doc> {
    /// The selections of every operation, spreads written out. A fragment
    /// that spreads itself has no end, so it is as large as can be.
    pub(crate) fn of(document: &'doc ExecutableDocument) -> usize {
        let mut size = Size {
            document,
            fragments: HashMap::new(),
        };
        let written = document.fragments.keys();
        let fragments = written.fold(0, |sum: usize, name| sum.max(size.fragment(name)));
        document
            .operations
            .iter()
            .map(|(_, operation)| size.set(&operation.node.selection_set.node))
            .fold(fragments, usize::saturating_add)
    }

    fn set(&mut self, set: &'doc SelectionSet) -> usize {
        set.items.iter().fold(0, |sum: usize, item| {
            let inside = match &item.node {
                Selection::Field(field) => self.set(&field.node.selection_set.node),
                Selection::InlineFragment(inline) => self.set(&inline.node.selection_set.node),
                Selection::FragmentSpread(spread) => self.fragment(&spread.node.fragment_name.node),
            };
            sum.saturating_add(1).saturating_add(inside)
        })
    }

    fn fragment(&mut self, name: &'doc Name) -> usize {
        if let Some(counted) = self.fragments.get(name) {
            return counted.unwrap_or(usize::MAX);
        }
        let Some(fragment) = self.document.fragments.get(name) else {
            return 0;
        };
        self.fragments.insert(name, None);
        let counted = self.set(&fragment.node.selection_set.node);
        self.fragments.insert(name, Some(counted));
        counted
    }
}
