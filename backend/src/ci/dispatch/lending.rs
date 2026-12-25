//! Whether this box lends its runner: the saved setting and the clock.

use super::{Ci, Lend};
use chrono::Timelike;
use losos_ci_core::dispatch::Window;

impl Ci {
    pub fn lend(&self) -> Lend {
        Lend::saved(self.store.setting("lend").ok().flatten().as_deref())
    }

    pub(crate) fn set_lend(&self, lend: Lend) -> anyhow::Result<()> {
        self.store.set_setting("lend", lend.as_str())
    }

    /// Whether the runner takes other boxes' jobs right now.
    pub fn lending_now(&self) -> bool {
        let now = chrono::Local::now();
        let window = self
            .window
            .as_ref()
            .map(|(start, end)| Window::new(start, end));
        self.lend().at(window, now.hour() * 60 + now.minute())
    }
}
