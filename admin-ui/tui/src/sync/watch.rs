//! Pass after pass, for as long as the program runs.

use std::time::{Duration, Instant};

use super::pass::Pass;
use super::status::{Stage, Status};
use crate::problem::Result;

/// Syncing that keeps going.
#[derive(losos_fields::Fields)]
#[fields(new)]
pub struct Watch<'a> {
    pass: Pass<'a>,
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
        let _held = self.pass.folder().lock()?;
        #[cfg(windows)]
        let shown = super::explorer::Explorer::show(&self.pass);
        let mut goes_on = || goes_on() && self.pass.folder().wanted();
        while goes_on() {
            if self.pass.folder().paused() {
                self.hold(&mut goes_on, &mut seen);
                continue;
            }
            let started = Instant::now();
            let done = self.once(&mut seen);
            let failed = done.is_err();
            #[cfg(windows)]
            if let (Some(shown), Ok(report)) = (&shown, &done) {
                shown.mark(report.settled());
            }
            let rest = Watch::rest(started.elapsed(), failed);
            let until = Instant::now() + rest;
            while goes_on() && !self.pass.folder().paused() && Instant::now() < until {
                std::thread::sleep(Duration::from_millis(250));
            }
        }
        #[cfg(windows)]
        if let Some(shown) = shown.filter(|_| !self.pass.folder().wanted()) {
            shown.end();
        }
        Ok(())
    }

    /// Say that it is paused, and wait until it no longer is.
    fn hold(&self, goes_on: &mut impl FnMut() -> bool, seen: &mut impl FnMut(&Status)) {
        let folder = self.pass.folder();
        let status = self.pass.status().with_stage(Stage::Paused);
        if let Err(error) = status.save(folder.state()) {
            tracing::warn!(%error, "the status could not be written");
        }
        seen(&status);
        while goes_on() && folder.paused() {
            std::thread::sleep(Duration::from_millis(250));
        }
    }

    /// Sync once, with the status kept in the record.
    ///
    /// # Errors
    /// The pass's own.
    pub fn once(&self, mut seen: impl FnMut(&Status)) -> Result<super::Report> {
        let state = self.pass.folder().state();
        let mut last = Status::load(state);
        if matches!(last.stage(), Stage::Off | Stage::Paused | Stage::Failed) {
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
            if problem.code() == "losos::sync::paused" {
                return;
            }
            tell(
                &Status::default()
                    .with_stage(Stage::Failed)
                    .with_folder(self.pass.folder().at().display().to_string())
                    .with_detail(Some(problem.message().clone())),
            );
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
mod tests;
