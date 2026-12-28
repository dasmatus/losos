//! The step the install screen is at.

use crate::install_console::Console;

impl Console {
    /// Move the splash's mark to plan step `step`, noting it for a problem
    /// report the first time.
    pub(super) fn show_step(&mut self, step: usize, noted: &mut Option<usize>) {
        self.set_current(step);
        let Some((splash, p)) = self.screen_mut().as_mut() else {
            return;
        };
        if *noted != Some(step) {
            *noted = Some(step);
            if let Some(s) = p.steps().get(step) {
                crate::install_report::note_step(s.doing(), step + 1, p.steps().len());
            }
        }
        if p.current() != step {
            p.set_current(step);
            splash.show_progress(p);
        }
    }
}
