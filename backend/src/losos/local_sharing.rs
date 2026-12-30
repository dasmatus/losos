//! Sharing with the box's own network (`losos.sharingLocally`) used to pause
//! itself while no edge gateway answered. It needs none now, so a box that
//! an older build left paused goes back to what its owner had chosen.

use super::{building, commit_settings, Losos, MSG_STARTED};
use losos_state_core::overrides::Patch;

/// The pause an older build may have left behind.
pub struct LocalSharing;

impl LocalSharing {
    /// The owner moved the switch: nothing is left to go back to.
    pub(super) fn forget<L: Losos>(losos: &mut L) -> anyhow::Result<()> {
        let mut state = losos.load_state()?;
        if state.local_sharing_paused_at().is_some() {
            state.set_local_sharing_paused_at(None);
            losos.save_state(&state)?;
        }
        Ok(())
    }

    /// Turn sharing back on where the box had paused it, and rebuild;
    /// whether it did.
    ///
    /// # Errors
    /// Reading the state or the settings, or queueing the rebuild, failed.
    pub fn resume<L: Losos>(losos: &mut L) -> anyhow::Result<bool> {
        let mut state = losos.load_state()?;
        let running = state.rebuild().as_ref().is_some_and(|rebuild| {
            rebuild.state() == losos_state_core::model::RebuildState::Building
        });
        let paused = state.local_sharing_paused_at().is_some();
        if !paused || running || state.erase().is_some() || !state.claimed() {
            return Ok(false);
        }
        let before = losos.read_overrides()?;
        let lines: Vec<String> = before.lines().map(str::to_string).collect();
        let patched = Patch::new("sharingLocally", true).into_lines(&lines);
        let body = format!("{}\n", patched.join("\n"));
        losos.write_overrides(&body)?;
        commit_settings(
            losos,
            "Resume local sharing: it needs no edge gateway any more",
            &before,
            &body,
        );
        let job = losos.next_job_id()?;
        state.set_rebuild(Some(building(&job, MSG_STARTED)));
        state.set_local_sharing_paused_at(None);
        losos.save_state(&state)?;
        losos.spawn_rebuild(&job)?;
        Ok(true)
    }
}
