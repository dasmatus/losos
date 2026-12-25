//! Taking a configuration pushed to LosOS Repos: the commit the box is
//! behind goes through the same gates an Apply does, then the branch is
//! fast-forwarded and a rebuild queued.

use super::{gate_overrides, note_chosen_name, queue_rebuild, Losos, MSG_STARTED};
use crate::config_repo::{Stamped, SyncReport};
use crate::model::RebuildState;
use losos_states::State;

/// One fast-forward from the box's `head` to the pushed `remote`.
#[derive(losos_fields::Fields)]
#[fields(build)]
pub(super) struct Pull<'a, L: Losos> {
    appliance: &'a mut L,
    head: &'a str,
    remote: &'a str,
}

impl<L: Losos> Pull<'_, L> {
    /// Take the pushed commit, or say why it waits or was refused.
    pub(super) fn take(&mut self) -> anyhow::Result<SyncReport> {
        let building = self
            .appliance
            .load_state()?
            .rebuild()
            .as_ref()
            .is_some_and(|rebuild| rebuild.state() == RebuildState::Building);
        let short = self.short();
        if building {
            return Ok(Stamped::report(
                State::Waiting,
                "LosOS Repos has a newer configuration; it is picked up when the running rebuild finishes.",
            ));
        }
        if let Some(why) = self
            .appliance
            .config_changed_paths(self.head, self.remote)?
            .refusal()
        {
            return Ok(Stamped::report(
                State::Refused,
                format!(
                    "The pushed configuration {short} was not taken: {why}. Change only that file and push again."
                ),
            ));
        }
        let Some(body) = self
            .appliance
            .config_show(self.remote, "modules/overrides.nix")?
        else {
            return Ok(Stamped::report(
                State::Refused,
                format!(
                    "The pushed commit {short} has no modules/overrides.nix, so it was not taken."
                ),
            ));
        };
        if let Err(why) = gate_overrides(self.appliance, &body) {
            return Ok(Stamped::report(
                State::Refused,
                format!(
                    "The pushed configuration {short} was not taken: {why}. Fix it and push again."
                ),
            ));
        }
        let before = self.appliance.read_overrides()?;
        self.appliance.config_fast_forward(self.remote)?;
        note_chosen_name(self.appliance, &before, &body)?;
        queue_rebuild(self.appliance, MSG_STARTED)?;
        Ok(Stamped::report(
            State::Ok,
            format!("Took {short} from LosOS Repos; rebuilding."),
        ))
    }

    /// The pushed commit as a person reads it.
    fn short(&self) -> String {
        self.remote.chars().take(10).collect()
    }
}
