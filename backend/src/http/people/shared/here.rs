//! What a set of people is held against on this box.

use std::collections::BTreeSet;

use losos_people_core::shared_take::Local;

use crate::http::Api;

/// What this box knows about its people beside the people file.
pub(super) struct Here<'a> {
    api: &'a Api,
    held: BTreeSet<String>,
}

impl Local for Here<'_> {
    fn password_at(&self, name: &str) -> u64 {
        self.api.login.password_at(name)
    }

    fn suspended(&self, name: &str) -> bool {
        self.held.contains(name)
    }

    fn address(&self, name: &str) -> String {
        self.api.mail_domain.address(name)
    }
}

impl<'a> Here<'a> {
    pub(super) fn new(api: &'a Api) -> Self {
        let holds = api.moderation.holds();
        let held = holds.iter().filter(|(_, hold)| hold.suspended().is_some());
        let held = held.map(|(name, _)| name.clone()).collect();
        Self { api, held }
    }
}
