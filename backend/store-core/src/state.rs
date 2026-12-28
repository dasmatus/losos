//! The store's own document: what is installed and what is shared.

use alloc::{string::String, vec::Vec};
use serde::{Deserialize, Serialize};

use crate::{
    AdminAct, Forbidden, Missing, StoreInstalled, StoreInstalledList, StoreKind, StoreShare,
    StoreShareList,
};

/// What lives in `/var/lib/losos/store/store.json`. The shape is fixed: the
/// sync worker reads the aggregate, and one file per installed item beside
/// it, without asking lososd.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get, edit(installed))]
pub struct State {
    #[serde(default)]
    installed: Vec<StoreInstalled>,
    #[serde(default)]
    shares: Vec<StoreShare>,
}

impl State {
    /// The install id a fresh random token gives, or nothing when a record
    /// already has it.
    #[must_use]
    pub fn free_id(&self, token: &str) -> Option<String> {
        let id: String = "ins-".chars().chain(token.chars().take(16)).collect();
        (!self.installed.iter().any(|record| *record.id() == id)).then_some(id)
    }

    /// Where the record `id` is, for the person whose LosOS Cloud is `viewer`.
    ///
    /// # Errors
    /// No record has that id, or it is another person's.
    pub fn installed_at(&self, id: &str, viewer: &str) -> Result<usize, Missing> {
        self.installed
            .iter()
            .position(|record| *record.id() == id && record.seen_by(viewer))
            .ok_or_else(|| Missing::new("no installed item has that id".into()))
    }

    /// Take out the record at `at`, a place [`Self::installed_at`] gave.
    /// Removing a service is the same whole-box change as installing one.
    ///
    /// # Errors
    /// The record is a service's and the caller is not an administrator.
    pub fn remove(&mut self, at: usize, admin: bool) -> Result<(), Forbidden> {
        if self.installed[at].kind() == StoreKind::Service {
            AdminAct::RemoveService.allow(admin)?;
        }
        self.installed.remove(at);
        Ok(())
    }

    /// The box's items and the templates of the person `viewer`, without
    /// the settings an item was given.
    #[must_use]
    pub fn shown_to(self, viewer: &str) -> StoreInstalledList {
        let mut items = self.installed;
        items.retain(|record| record.seen_by(viewer));
        for item in &mut items {
            item.set_values(None);
        }
        let total = items.len();
        StoreInstalledList::new(items, total)
    }

    /// Keep `share`, in place of one with the same token.
    pub fn keep_share(&mut self, share: StoreShare) {
        self.shares.retain(|kept| *kept.token() != *share.token());
        self.shares.push(share);
    }

    /// Take out the share `token` names.
    ///
    /// # Errors
    /// No share has that token.
    pub fn take_share(&mut self, token: &str) -> Result<StoreShare, Missing> {
        let at = self.shares.iter().position(|share| *share.token() == token);
        at.map(|at| self.shares.remove(at))
            .ok_or_else(|| Missing::new("no share has that token".into()))
    }

    /// Everything this box has shared.
    #[must_use]
    pub fn share_list(self) -> StoreShareList {
        let total = self.shares.len();
        StoreShareList::new(self.shares, total)
    }
}
