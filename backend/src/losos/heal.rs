//! Commits to the configuration repository of a box that may have lost
//! power. A machine stopped in the middle of a write leaves empty objects
//! and a broken branch, and Nix then refuses to read `/etc/nixos` at all:
//! no Apply and no nightly update. So a commit that fails has the
//! repository checked, and repaired when that is why.

use super::Losos;

/// One commit of everything in `/etc/nixos`.
#[derive(losos_fields::Fields)]
#[fields(get, parts, new)]
pub(super) struct Commit<'a> {
    subject: &'a str,
    body: &'a str,
}

impl Commit<'_> {
    /// The box's first commit, or the one that takes in loose changes.
    pub(super) fn of_loose_changes<L: Losos>(appliance: &mut L) -> anyhow::Result<Self> {
        let subject = if appliance.config_head()?.is_none() {
            "Configuration as installed"
        } else {
            "Uncommitted changes"
        };
        Ok(Commit { subject, body: "" })
    }

    /// Commit, repairing a damaged repository and trying once more when the
    /// first try fails. Any other failure is returned as it is.
    pub(super) fn make<L: Losos>(&self, appliance: &mut L) -> anyhow::Result<Option<String>> {
        match appliance.config_commit(self.subject, self.body) {
            Err(why) if appliance.config_heal()? => {
                tracing::warn!(error = ?why, "the configuration repository was damaged; repaired it");
                appliance.config_commit(self.subject, self.body)
            }
            answer => answer,
        }
    }

    /// [`Commit::make`] before a build: damage a commit does not run into
    /// still stops Nix, so the repository is checked first. A check that
    /// cannot run is logged, and the commit goes ahead.
    pub(super) fn make_for_a_build<L: Losos>(
        &self,
        appliance: &mut L,
    ) -> anyhow::Result<Option<String>> {
        match appliance.config_heal() {
            Ok(true) => tracing::warn!("the configuration repository was damaged; repaired it"),
            Ok(false) => {}
            Err(e) => tracing::warn!(error = ?e, "the configuration repository was not checked"),
        }
        self.make(appliance)
    }
}
