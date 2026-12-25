//! What the Store's list of installed items shows a person.

use super::StoreInstalledList;
use crate::losos::Losos;

impl StoreInstalledList {
    /// `GET /api/store/installed` for the person whose LosOS Cloud is
    /// `viewer`: the box's items and that person's own templates, without
    /// the settings an item was given.
    pub(crate) fn shown_to<L: Losos + ?Sized>(losos: &mut L, viewer: &str) -> anyhow::Result<Self> {
        let mut items = losos.load_store()?.installed;
        items.retain(|item| item.seen_by(viewer));
        for item in &mut items {
            item.values = None;
        }
        Ok(Self {
            total: items.len(),
            items,
        })
    }
}
