//! The panes of Settings, by address.

use super::{PANES, TOP_LEVEL};
use alloc::format;
use alloc::string::String;

/// The panes of Settings, by address.
pub struct Panes;

impl Panes {
    /// The script page's address of a pane.
    #[must_use]
    pub fn pane_path(pane: &str) -> String {
        if TOP_LEVEL.contains(&pane) {
            format!("/{pane}")
        } else {
            format!("/settings/{pane}")
        }
    }

    /// The pane a script page's address shows, if it is one.
    #[must_use]
    pub fn pane_at(path: &str) -> Option<&'static str> {
        let path = path.trim_end_matches('/');
        if path == "/settings" {
            return Some("network");
        }
        PANES
            .iter()
            .map(|(id, _, _)| *id)
            .find(|id| Self::pane_path(id) == path)
    }
}
