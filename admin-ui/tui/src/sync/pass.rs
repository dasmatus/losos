//! One pass over the folder and the box.

use std::fs;

use super::apply::{Apply, Outcome};
use super::base::Base;
use super::folder::Folder;
use super::local::Local;
use super::plan::{Sides, Step};
use super::remote::Remote;
use super::status::{Stage, Status};
use crate::computer::Credential;
use crate::problem::{Problem, Result};
use crate::tr;

/// What a pass came to.
#[derive(Debug, Clone, Default, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(settled, skipped, again))]
pub struct Report {
    changed: usize,
    /// The paths both sides now have the same at.
    settled: Vec<String>,
    /// Files left as they are, and why.
    skipped: Vec<String>,
    /// What moved meanwhile, so another pass finds more to do.
    again: Vec<String>,
}

/// A pass, ready to run.
#[derive(losos_fields::Fields)]
#[fields(get(folder, credential, pin), build)]
pub struct Pass<'a> {
    folder: &'a Folder,
    credential: &'a Credential,
    /// The certificate the box is held to.
    pin: Option<&'a str>,
    /// This computer's name, for a second copy.
    device: &'a str,
}

impl Pass<'_> {
    /// Run passes until nothing moves, telling `seen` how far it is.
    ///
    /// # Errors
    /// When the box or the folder cannot be reached, or one of them is not
    /// the one of the last pass.
    pub fn settle(&self, mut seen: impl FnMut(&Status)) -> Result<Report> {
        let mut all = Report::default();
        for _ in 0..5 {
            let report = self.run(&mut seen)?;
            all.changed += report.changed;
            all.settled.extend(report.settled);
            all.skipped = report.skipped;
            all.again = report.again;
            if all.again.is_empty() {
                break;
            }
        }
        let moving = all.again.iter();
        all.skipped
            .extend(moving.map(|path| tr!("tui.sync.moving", path = path)));
        seen(
            &self
                .status()
                .with_stage(Stage::Synced)
                .with_skipped(all.skipped.clone()),
        );
        Ok(all)
    }

    /// The first word of a pass: looking.
    pub(super) fn status(&self) -> Status {
        Status::default()
            .with_stage(Stage::Syncing)
            .with_folder(self.folder.at().display().to_string())
    }

    fn run(&self, seen: &mut impl FnMut(&Status)) -> Result<Report> {
        let mut base = self.base()?;
        let local = Local::new(self.folder.at().clone());
        let remote = Remote::new(self.credential, self.pin);
        let there = remote.look(&base)?;
        if *base.cloud() != *there.cloud() {
            // Another cloud agreed on nothing yet.
            base.agreed_mut().clear();
            base.cloud_mut().clone_from(there.cloud());
        }
        let here = local.scan().map_err(|error| Pass::disk(&error))?;
        let sides = Sides::build()
            .here(&here)
            .there(there.tree())
            .base(base.agreed())
            .done();
        let steps = sides.steps();
        let total = steps.iter().filter(|step| step.counts()).count();
        // Until all of it is done, what is saved must not pass for the whole.
        base.etag_mut().clear();
        let mut report = Report::default();
        report.skipped.extend(
            there
                .unfit()
                .iter()
                .map(|path| tr!("tui.sync.unfit", path = path)),
        );
        let mut apply = Apply::build()
            .local(&local)
            .remote(&remote)
            .here(&here)
            .there(there.tree())
            .base(&mut base)
            .device(self.device)
            .done();
        for (at, step) in steps.iter().enumerate() {
            self.unpaused(apply.base())?;
            let outcome = apply.step(step);
            self.note(&mut report, step, outcome, apply.base_mut())?;
            if step.counts() {
                seen(&self.status().with_done(report.changed).with_total(total));
            }
            if at % 50 == 49 {
                apply
                    .base()
                    .save(self.folder.state())
                    .map_err(|error| Pass::disk(&error))?;
            }
        }
        if report.changed == 0 && report.skipped.is_empty() && report.again.is_empty() {
            base.etag_mut().clone_from(there.etag());
        }
        base.save(self.folder.state())
            .map_err(|error| Pass::disk(&error))?;
        Ok(report)
    }

    /// Count what `step` came to; what was agreed on so far is kept when the
    /// box goes away.
    fn note(
        &self,
        report: &mut Report,
        step: &Step,
        outcome: Result<Outcome>,
        base: &mut Base,
    ) -> Result<()> {
        match outcome {
            Ok(Outcome::Done) => {
                report.changed += usize::from(step.counts());
                report.settled.push(step.path().to_string());
            }
            Ok(Outcome::Again) => {
                base.doubt(step.path());
                report.again.push(step.path().to_string());
            }
            Ok(Outcome::Skipped(why)) => {
                base.doubt(step.path());
                report.skipped.push(step.left(&why));
            }
            Err(problem) => {
                base.doubt(step.path());
                base.save(self.folder.state())
                    .map_err(|error| Pass::disk(&error))?;
                return Err(problem);
            }
        }
        Ok(())
    }

    /// The record of this folder with this box and person. A folder that was
    /// synced before and is not there now, or is a drive that is not
    /// plugged in, stops here: to go on would empty the cloud.
    fn base(&self) -> Result<Base> {
        let (at, credential) = (self.folder.at(), self.credential);
        let base = Base::load(self.folder.state());
        if base.anothers(at, credential.user()) {
            let said = tr!("tui.sync.person", folder = at.display().to_string());
            return Err(Problem::new("losos::sync::person", said));
        }
        let same = *base.folder() == *at
            && *base.user() == *credential.user()
            && *base.url() == *credential.url();
        let mark = at.join(".losos-part-sync");
        if same && !base.agreed().is_empty() {
            if !mark.exists() {
                let said = tr!("tui.sync.gone", folder = at.display().to_string());
                return Err(Problem::new("losos::sync::gone", said).help(tr!("tui.sync.goneHelp")));
            }
            return Ok(base);
        }
        fs::create_dir_all(at).map_err(|error| Pass::disk(&error))?;
        Local::mark(&mark).map_err(|error| Pass::disk(&error))?;
        // Whose files these are is known before the first of them comes.
        let base = base.turned(credential.url(), credential.user(), at);
        base.save(self.folder.state())
            .map_err(|error| Pass::disk(&error))?;
        Ok(base)
    }

    pub(super) fn disk(error: &std::io::Error) -> Problem {
        Problem::new("losos::sync::folder", error.to_string())
    }
}
