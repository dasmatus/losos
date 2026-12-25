//! What the seeding remembers from one start to the next.

use super::super::server::State;
use super::record_path;
use losos_forge_core::seed::Record;

/// What the seeding remembers from one start to the next.
pub(super) struct KeptState;

impl KeptState {
    pub(super) fn load(state: &State) -> Option<Record> {
        let text = std::fs::read_to_string(record_path(state)).ok()?;
        serde_json::from_str(&text).ok()
    }

    pub(super) fn save(state: &State, rec: &Record) -> anyhow::Result<()> {
        if let Some(parent) = record_path(state).parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(record_path(state), serde_json::to_vec_pretty(rec)?)?;
        Ok(())
    }
}
