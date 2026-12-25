//! Ending a suspension whose time is up.

use super::Moderation;

impl Moderation {
    /// End the holds whose time has come: mutes are dropped, and each
    /// suspension that ended is handed to `enable` and dropped once it
    /// says the account is open again. Returns the names let back in.
    pub(crate) fn lift_due(
        &self,
        now: u64,
        mut enable: impl FnMut(&str) -> anyhow::Result<()>,
    ) -> anyhow::Result<Vec<String>> {
        let guard = self.guard();
        let mut doc = self.read()?;
        let lifted = doc.lift_due(now, |name| {
            enable(name)
                .inspect_err(|e| tracing::warn!(error = ?e, name, "a suspension could not end"))
                .is_ok()
        });
        if !lifted.is_empty() {
            self.write(&doc)?;
        }
        drop(guard);
        for name in lifted.unmuted() {
            self.note(now, "box", "mute ended", Some(name), "");
        }
        for name in lifted.back() {
            self.note(now, "box", "suspension ended", Some(name), "");
        }
        Ok(lifted.back().clone())
    }
}
