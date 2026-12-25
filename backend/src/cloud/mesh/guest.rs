//! What a guest of a share may do.

use super::db::OutState;
use super::Mesh;
use crate::cloud::collab::store::FileId;
use crate::cloud::collab::store::Perm;
use losos_cloud_core::mesh::Address;

impl Mesh {
    /// What `login` may do with `file` when `login` is a person on another
    /// box (`bob@boxb`). The cloud's store asks this for such logins.
    pub fn guest_access(&self, login: &str, file: FileId) -> Perm {
        let Some((_, remote)) = Address::split(login) else {
            return Perm::None;
        };
        self.db
            .outgoing_of_recipient(login, remote)
            .into_iter()
            .filter(|s| s.state() == OutState::Accepted && self.within(s, file))
            .map(|s| s.perm())
            .max()
            .unwrap_or(Perm::None)
    }
}
