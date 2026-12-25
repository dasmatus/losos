//! How far a share sent to this box has come.

use super::Db;
use losos_db::params;

impl Db {
    pub(crate) fn set_in_state(
        &self,
        remote: &str,
        id: &str,
        state: losos_states::State,
    ) -> losos_db::Result<bool> {
        Ok(self.c().execute(
            "UPDATE incoming_mesh SET state = ?3 WHERE remote = ?1 AND id = ?2",
            params![remote, id, state.as_str()],
        )? > 0)
    }

    pub(crate) fn set_unsynced(&self, id: &str, unsynced: bool) -> losos_db::Result<()> {
        self.c().execute(
            "UPDATE incoming_mesh SET unsynced = ?2 WHERE id = ?1",
            params![id, unsynced],
        )?;
        Ok(())
    }
}
