//! One build, start to finish: write, check, try (an app, in the page), and
//! fix what was found, until nothing is or the fixes run out.

use std::time::{Duration, Instant};

use super::{
    Attempt, Best, Build, Compiled, Config, Ending, Ollama, Repair, Request, Shared, Slot,
    StepKind, Trial, TryReport,
};

/// What one build runs with: its settings, its request and where it keeps
/// its progress.
pub(super) struct Run {
    pub(super) config: Config,
    pub(super) req: Request,
    pub(super) id: String,
    pub(super) slot: Slot,
    pub(super) shared: Shared,
}

impl Run {
    fn update(&self, change: impl FnOnce(&mut Build)) {
        if let Some(build) = self.shared.lock().builds.get_mut(&self.id) {
            change(build);
        }
    }

    fn stopped(&self) -> bool {
        self.shared.lock().builds.stopped(&self.id)
    }

    fn begin(&self, kind: StepKind) {
        self.update(|build| build.begin(kind, Shared::now()));
    }

    fn end(&self, problems: &[String], shown: Vec<String>, skipped: bool) {
        self.update(|build| build.end(problems, shown, skipped));
    }

    /// Run the build and record how it ended.
    pub(super) fn go(&self) {
        let mut best = Best::default();
        let mut failure: Option<anyhow::Error> = None;
        let mut repair: Option<Repair> = None;
        for round in 0..=self.req.kind.fixes() {
            if self.stopped() {
                break;
            }
            match self.round(round, repair.as_ref(), &mut best) {
                Ok(Some(next)) => repair = Some(next),
                Ok(None) => break,
                Err(e) => {
                    if best.is_empty() {
                        failure = Some(e);
                    } else {
                        tracing::warn!(error = ?e, "a build's fix failed");
                    }
                    break;
                }
            }
        }
        self.finish(best, failure.as_ref());
    }

    /// One write or fix, its check and its try, and what goes back to the
    /// model. `None` is the end of the loop.
    fn round(
        &self,
        round: usize,
        repair: Option<&Repair>,
        best: &mut Best,
    ) -> anyhow::Result<Option<Repair>> {
        self.begin(if round == 0 {
            StepKind::Write
        } else {
            StepKind::Fix
        });
        let progress = |lines| self.update(|build| build.lines = lines);
        let answer = Ollama(&self.config).answer(&self.req, repair, &self.slot, &progress);
        self.end(&[], Vec::new(), false);
        let answer = answer?;
        if self.stopped() {
            return Ok(None);
        }
        let name_chars = crate::user_apps::Limit::NameChars.size();
        let attempt = Attempt::judge(self.req.kind, answer, name_chars, |source| {
            let checked = crate::jsx::check(source);
            Compiled {
                code: checked.code,
                problems: checked.problems,
            }
        });
        let findings = self.check(&attempt, round);
        let next = best.weigh(&self.req, round, attempt, findings);
        if let Some(repair) = &next {
            tracing::info!(round, note = %repair.note, "a build goes back to the model");
        }
        Ok(next)
    }

    /// Check the answer, and try an app that passed in the page.
    fn check(&self, attempt: &Attempt, round: usize) -> Vec<String> {
        self.begin(StepKind::Check);
        let mut findings = attempt.findings(&self.req);
        self.end(&findings, Vec::new(), false);
        if let Some(code) = attempt.to_try(&findings) {
            findings.extend(self.try_in_page(code, round));
        }
        findings
    }

    /// Hand the app to the page to try, and read what it found.
    fn try_in_page(&self, code: &str, round: usize) -> Vec<String> {
        self.begin(StepKind::Try);
        let trial = Trial {
            id: format!("t{round}"),
            code: code.to_string(),
        };
        self.update(|build| build.ask(trial.clone()));
        let report = self.wait_for_report(&trial.id);
        self.update(|build| build.trial = None);
        if let Some(report) = report {
            let found = report.problems();
            self.end(&found, report.shown, false);
            found
        } else {
            self.end(&[], Vec::new(), true);
            Vec::new()
        }
    }

    /// Wait for the page's report on `trial`, until [`Config::try_wait`]
    /// runs out or the build is stopped.
    fn wait_for_report(&self, trial: &str) -> Option<TryReport> {
        let deadline = Instant::now() + self.config.try_wait;
        loop {
            let report = self.shared.lock().builds.take_report(&self.id, trial);
            if report.is_some() {
                return report;
            }
            if self.stopped() || Instant::now() >= deadline {
                return None;
            }
            std::thread::sleep(Duration::from_millis(200));
        }
    }

    /// Record how the build ended.
    fn finish(&self, best: Best, failure: Option<&anyhow::Error>) {
        let error = failure.map(|e| format!("{e:#}"));
        let ending = self.shared.lock().builds.finish(
            &self.id,
            Shared::now(),
            best.into_kept(),
            error.as_deref(),
        );
        match ending {
            Ending::Done(problems) if !problems.is_empty() => {
                tracing::info!(?problems, "a build kept work with mistakes");
            }
            Ending::Nothing(fault) => tracing::info!(?fault, "a build made nothing"),
            Ending::Failed => {
                if let Some(e) = failure {
                    tracing::warn!(error = ?e, "a build failed");
                }
            }
            Ending::Gone | Ending::Done(_) => {}
        }
    }
}
