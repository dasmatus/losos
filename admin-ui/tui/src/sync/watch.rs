//! Pass after pass, for as long as the program runs.

use std::time::{Duration, Instant};

use super::pass::Pass;
use super::status::{Stage, Status};
use crate::problem::Result;

/// Syncing that keeps going.
pub struct Watch<'a> {
    pub pass: Pass<'a>,
}

impl Watch<'_> {
    /// Sync while `goes_on` and the folder is wanted, telling `seen` every change of status.
    ///
    /// # Errors
    /// When another program syncs the folder, or its record cannot be
    /// written. A box out of reach is a status, and it is tried again.
    pub fn run(
        &self,
        mut goes_on: impl FnMut() -> bool,
        mut seen: impl FnMut(&Status),
    ) -> Result<()> {
        let _held = self.pass.folder.lock()?;
        #[cfg(windows)]
        let shown = super::explorer::Explorer::show(&self.pass);
        let mut goes_on = || goes_on() && self.pass.folder.wanted();
        while goes_on() {
            let started = Instant::now();
            let done = self.once(&mut seen);
            let failed = done.is_err();
            #[cfg(windows)]
            if let (Some(shown), Ok(report)) = (&shown, &done) {
                shown.mark(&report.settled);
            }
            let rest = Watch::rest(started.elapsed(), failed);
            let until = Instant::now() + rest;
            while goes_on() && Instant::now() < until {
                std::thread::sleep(Duration::from_millis(250));
            }
        }
        #[cfg(windows)]
        if let Some(shown) = shown.filter(|_| !self.pass.folder.wanted()) {
            shown.end();
        }
        Ok(())
    }

    /// Sync once, with the status kept in the record.
    ///
    /// # Errors
    /// The pass's own.
    pub fn once(&self, mut seen: impl FnMut(&Status)) -> Result<super::Report> {
        let state = &self.pass.folder.state;
        let mut last = Status::load(state);
        if matches!(last.stage, Stage::Off | Stage::Failed) {
            last = self.pass.status();
            seen(&last);
        }
        let mut tell = |status: &Status| {
            // A look that finds nothing is not worth a flicker.
            if *status != last {
                last = status.clone();
                if let Err(error) = status.save(state) {
                    tracing::warn!(%error, "the status could not be written");
                }
                seen(status);
            }
        };
        self.pass.settle(&mut tell).inspect_err(|problem| {
            tell(&Status {
                stage: Stage::Failed,
                folder: self.pass.folder.at.display().to_string(),
                detail: Some(problem.message.clone()),
                ..Status::default()
            });
        })
    }

    /// A large folder takes a while to look through, so it rests longer:
    /// looking stays under a twentieth of the time.
    fn rest(took: Duration, failed: bool) -> Duration {
        let least = Duration::from_secs(if failed { 60 } else { 10 });
        least.max(took.saturating_mul(20).min(Duration::from_secs(600)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_slow_look_rests_longer_and_a_failure_a_minute() {
        let rest = |millis, failed| Watch::rest(Duration::from_millis(millis), failed).as_secs();
        assert_eq!(rest(5, false), 10);
        assert_eq!(rest(2_000, false), 40);
        assert_eq!(rest(120_000, false), 600);
        assert_eq!(rest(5, true), 60);
    }
}
