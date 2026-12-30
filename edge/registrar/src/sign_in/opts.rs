//! `serve --sign-in-boxes all|ID,ID`: which boxes people can be sent to.

use std::collections::BTreeSet;

/// `None` lists every box of this edge.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SignInOpts {
    only: Option<BTreeSet<String>>,
}

impl SignInOpts {
    /// The flag's value.
    #[must_use]
    pub fn new(boxes: &str) -> Self {
        let named: BTreeSet<String> = boxes
            .split(',')
            .map(|id| id.trim().to_string())
            .filter(|id| !id.is_empty())
            .collect();
        Self {
            only: (boxes.trim() != "all").then_some(named),
        }
    }

    pub(super) fn lists(&self, id: &str) -> bool {
        self.only.as_ref().is_none_or(|only| only.contains(id))
    }
}
