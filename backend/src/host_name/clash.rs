//! Drawing a picked name again when another box holds it.
//!
//! The rule is `losos-state-core`'s ([`Verdict`]). systemd-resolved tells of
//! a clash on the LAN, `losos-registrar announce` of one on an edge, in a file
//! (modules/proxy.nix); the scanner thread in `crate::io_backend` reads both.

use super::{HostName, Rename, Sighting, Verdict};
use crate::losos::Losos;

/// The box's name as last seen, to be settled if another box holds it.
#[derive(losos_fields::Fields)]
#[fields(names(sight), new)]
pub struct Clash<'a>(&'a Sighting);

impl Clash<'_> {
    /// Draw a new name and rebuild when [`Verdict::decide`] says so. `None`
    /// when nothing is to be done.
    pub(crate) fn settle<L: Losos>(&self, l: &mut L) -> anyhow::Result<Option<HostName>> {
        if !self.0.clashes() {
            return Ok(None);
        }
        let state = l.load_state()?;
        let before = l.read_overrides()?;
        let now = l.now();
        let current = match Verdict::decide(self.0, &state, &before, now) {
            Verdict::Keep => return Ok(None),
            Verdict::TooSoon(current) => {
                tracing::debug!(name = %current.value(), "another box holds this name; redrawn less than a day ago, so kept");
                return Ok(None);
            }
            Verdict::Redraw(current) => current,
        };
        let rename = Rename::draw(current, rand::random());
        let body = rename.to().write_into(&before);
        l.write_overrides(&body)?;
        crate::losos::commit_settings(l, "Rename", &before, &body);
        let mut state = l.load_state()?;
        state.set_host_name_redrawn_at(Some(now));
        l.save_state(&state)?;
        crate::losos::queue_rebuild(l, &rename.message())?;
        Ok(Some(rename.to().clone()))
    }
}

#[cfg(test)]
mod tests;
