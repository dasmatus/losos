//! A share another box offers this one.

use super::{perm_str, Db, Incoming};
use crate::cloud::convert::Signed as _;
use losos_db::params;

impl Db {
    /// Take a share offered by `remote`. An offer it already sent is
    /// updated (name, size, permission), keeping the person's answer.
    pub(crate) fn offer(&self, store: &Incoming) -> losos_db::Result<()> {
        self.c().execute(
            "INSERT INTO incoming_mesh (id, remote, owner_remote, owner_name, recipient, name, folder, size, perm, state, created, file_id)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, 'pending', ?10, ?11)
             ON CONFLICT (remote, id) DO UPDATE SET
               owner_name = excluded.owner_name, name = excluded.name, folder = excluded.folder,
               size = excluded.size, perm = excluded.perm",
            params![
                store.id,
                store.remote,
                store.owner_remote,
                store.owner_name,
                store.recipient,
                store.name,
                store.folder,
                store.size.signed(),
                perm_str(store.perm),
                store.created,
                store.file_id
            ],
        )?;
        Ok(())
    }
}
