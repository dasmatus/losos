//! One build, start to finish: write, check, try (an app, in the page), and
//! fix what was found, until nothing is or the fixes run out.

use std::process::Child;
use std::sync::{Arc, Mutex};

use super::{
    judge, lock, loop_note, rank, repair_note, stream, Build, Config, Inner, Kept, Kind, Made,
    Repair, Request, Status, Step, StepKind, Streamed, APP_FIXES, WIDGET_FIXES,
};

mod check;
mod finish;

/// What one build runs with: its settings, its request and where it keeps
/// its progress.
pub(super) struct Run<'a> {
    pub(super) config: &'a Config,
    pub(super) req: &'a Request,
    pub(super) id: &'a str,
    pub(super) slot: &'a Arc<Mutex<Option<Child>>>,
    pub(super) shared: &'a Arc<Mutex<Inner>>,
}

/// How a round of the build loop ended.
enum Round {
    /// Go back to the model with this repair.
    Again(Repair),
    /// The loop is over.
    Over,
}

impl Run<'_> {
    pub(super) fn update(&self, change: &mut dyn FnMut(&mut Build)) {
        let mut inner = lock(self.shared);
        if let Some(build) = inner.builds.iter_mut().find(|b| b.id == self.id) {
            change(build);
        }
    }

    pub(super) fn stopped(&self) -> bool {
        lock(self.shared)
            .builds
            .iter()
            .any(|b| b.id == self.id && b.status == Status::Stopped)
    }

    pub(super) fn begin(&self, kind: StepKind) {
        self.update(&mut |build| {
            build.steps.push(Step::new(kind));
            if matches!(kind, StepKind::Write | StepKind::Fix) {
                build.fixing = kind == StepKind::Fix;
                build.lines = 0;
            }
        });
    }

    pub(super) fn end(&self, problems: &[String], shown: Vec<String>, skipped: bool) {
        let mut shown = Some(shown);
        self.update(&mut |build| {
            if let Some(step) = build.steps.last_mut() {
                step.running = false;
                step.problems = problems.to_vec();
                step.shown = shown.take().unwrap_or_default();
                step.skipped = skipped;
            }
        });
    }

    /// Run the build and record how it ended.
    pub(super) fn go(&self) {
        let fixes = match self.req.kind {
            Kind::Widget => WIDGET_FIXES,
            Kind::App => APP_FIXES,
        };
        let mut kept: Option<Kept> = None;
        let mut failure: Option<anyhow::Error> = None;
        let mut repair: Option<Repair> = None;
        for round in 0..=fixes {
            if self.stopped() {
                break;
            }
            match self.round(round, fixes, repair.as_ref(), &mut kept, &mut failure) {
                Round::Again(next) => repair = Some(next),
                Round::Over => break,
            }
        }
        self.finish(kept, failure);
    }

    /// One write or fix, its check and its try.
    fn round(
        &self,
        round: usize,
        fixes: usize,
        repair: Option<&Repair>,
        kept: &mut Option<Kept>,
        failure: &mut Option<anyhow::Error>,
    ) -> Round {
        self.begin(if round == 0 {
            StepKind::Write
        } else {
            StepKind::Fix
        });
        let mut progress = |text: &str| {
            let lines = u32::try_from(text.lines().count()).unwrap_or(u32::MAX);
            self.update(&mut |build| build.lines = lines);
        };
        let answer = match stream(self.config, self.req, repair, self.slot, &mut progress) {
            Ok(answer) => answer,
            Err(e) => {
                self.end(&[], Vec::new(), false);
                if kept.is_none() {
                    *failure = Some(e);
                } else {
                    tracing::warn!(error = ?e, "a build's fix failed");
                }
                return Round::Over;
            }
        };
        self.end(&[], Vec::new(), false);
        if self.stopped() {
            return Round::Over;
        }
        let (_, made) = judge(self.req.kind, &answer);
        let findings = self.check(&answer, &made, round);
        self.weigh(round, fixes, answer, made, findings, kept)
    }

    /// Keep the answer if it is the best so far, and say whether it goes
    /// back to the model.
    fn weigh(
        &self,
        round: usize,
        fixes: usize,
        answer: Streamed,
        made: Made,
        findings: Vec<String>,
        kept: &mut Option<Kept>,
    ) -> Round {
        let better = kept
            .as_ref()
            .is_none_or(|k| rank(&made, findings.len()) >= rank(&k.made, k.findings.len()));
        let note = if answer.looped {
            Some(loop_note(self.req.kind))
        } else if findings.is_empty() {
            None
        } else {
            Some(repair_note(self.req.kind, &findings, &self.req.prompt))
        };
        let text = answer.text.clone();
        if better {
            *kept = Some(Kept {
                answer,
                made,
                findings,
            });
        }
        // A widget answer that made no widget at all rarely does better a
        // second time; nothing found wrong needs no fix.
        let Some(note) = note else {
            return Round::Over;
        };
        if round == fixes {
            return Round::Over;
        }
        tracing::info!(round, note = %note, "a build goes back to the model");
        Round::Again(Repair { answer: text, note })
    }
}
