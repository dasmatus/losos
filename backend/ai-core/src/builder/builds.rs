//! The builds lososd remembers, and the one that is running.

use alloc::collections::VecDeque;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use serde_json::{json, Value};

use super::{Build, Fault, Kept, Limit, Refused, Request, Status, TryReport};

/// The page's report on the running build's trial.
#[derive(Debug)]
struct Reported {
    build: String,
    trial: String,
    report: TryReport,
}

/// How a build ended, for the log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ending {
    /// It was stopped, or forgotten, before it ended.
    Gone,
    /// It kept work, with these mistakes still in it.
    Done(Vec<String>),
    /// The best answer made nothing.
    Nothing(Fault),
    /// The model gave no answer at all.
    Failed,
}

/// Every build in memory, newest first. A widget goes into the editor the
/// moment it is done, so a restart of lososd may forget them all.
#[derive(Debug, Default)]
pub struct Builds {
    recent: VecDeque<Build>,
    running: Option<String>,
    counter: u64,
    report: Option<Reported>,
}

impl Builds {
    /// The recent builds without their files.
    #[must_use]
    pub fn list(&self) -> Vec<Value> {
        self.recent.iter().map(Build::summary).collect()
    }

    /// One build.
    #[must_use]
    pub fn get(&self, id: &str) -> Option<&Build> {
        self.recent.iter().find(|build| *build.id() == id)
    }

    /// One build, to change.
    pub fn get_mut(&mut self, id: &str) -> Option<&mut Build> {
        self.recent.iter_mut().find(|build| *build.id() == id)
    }

    /// Start a build of `req` at `now`.
    ///
    /// # Errors
    /// 409 while one is running already.
    pub fn start(&mut self, req: &Request, now: u64) -> Result<Build, Refused> {
        if self.running.is_some() {
            return Err(Refused::new(
                409,
                "something is already being built; wait for it or stop it",
            ));
        }
        self.counter += 1;
        let build = Build::new(format!("b{now}-{}", self.counter), req, now);
        self.recent.push_front(build.clone());
        self.recent.truncate(Limit::KeptBuilds.value());
        self.running = Some(build.id().clone());
        Ok(build)
    }

    /// Free the slot of a build that could not be run.
    pub fn abandon(&mut self) {
        self.running = None;
    }

    /// Whether `id` is the build running now.
    #[must_use]
    pub fn runs(&self, id: &str) -> bool {
        self.running.as_deref() == Some(id)
    }

    /// Whether the owner stopped `id`.
    #[must_use]
    pub fn stopped(&self, id: &str) -> bool {
        self.get(id)
            .is_some_and(|build| build.status() == Status::Stopped)
    }

    /// Stop a build. Stopping one that has finished is not an error; it is
    /// already stopped.
    ///
    /// # Errors
    /// 404 for a build the box does not know.
    pub fn stop(&mut self, id: &str, now: u64) -> Result<Build, Refused> {
        let build = self.get_mut(id).ok_or_else(Refused::unknown_build)?;
        if build.status() == Status::Running {
            build.set_status(Status::Stopped);
            build.set_finished_at(Some(now));
        }
        Ok(build.clone())
    }

    /// Take the page's report on the try `id` asked for.
    ///
    /// # Errors
    /// 404 for a build the box does not know, 409 when it asks for no try
    /// or for another one, or has its report already.
    pub fn tried(&mut self, id: &str, trial: &str, report: TryReport) -> Result<Value, Refused> {
        let build = self.get(id).ok_or_else(Refused::unknown_build)?;
        let asked = build.trial().as_ref().map(|asked| asked.id().as_str()) == Some(trial);
        if !asked || self.reported(id, trial) {
            return Err(Refused::new(409, "the build is not waiting for that try"));
        }
        self.report = Some(Reported {
            build: id.to_string(),
            trial: trial.to_string(),
            report,
        });
        Ok(json!({ "taken": true }))
    }

    fn reported(&self, id: &str, trial: &str) -> bool {
        self.report
            .as_ref()
            .is_some_and(|kept| kept.build == id && kept.trial == trial)
    }

    /// The page's report on `trial`, once it is in; it is handed over once.
    pub fn take_report(&mut self, id: &str, trial: &str) -> Option<TryReport> {
        if !self.reported(id, trial) {
            return None;
        }
        self.report.take().map(|kept| kept.report)
    }

    /// Record how the build ended at `now`: the best answer kept, or the
    /// error the model failed with.
    pub fn finish(
        &mut self,
        id: &str,
        now: u64,
        kept: Option<Kept>,
        failure: Option<&str>,
    ) -> Ending {
        self.running = None;
        self.report = None;
        let Some(build) = self.get_mut(id) else {
            return Ending::Gone;
        };
        build.set_trial(None);
        if build.status() == Status::Stopped {
            return Ending::Gone;
        }
        build.set_finished_at(Some(now));
        build.set_fixing(false);
        if let Some(kept) = kept {
            return build.keep(kept);
        }
        build.set_status(Status::Failed);
        build.set_fault(Some(failure.map_or(Fault::Upstream, Fault::of_failure)));
        Ending::Failed
    }
}
