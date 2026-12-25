//! The best answer of a build so far, and whether to ask for another.

use alloc::string::String;
use alloc::vec::Vec;

use super::{Attempt, Repair, Request};

/// An answer worth keeping, and what was found wrong with it.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, parts, new)]
pub struct Kept {
    attempt: Attempt,
    findings: Vec<String>,
}

/// The best answer of a build so far.
#[derive(Debug, Default)]
pub struct Best {
    kept: Option<Kept>,
}

impl Best {
    /// Whether no answer was kept yet.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.kept.is_none()
    }

    /// The answer the build ends with.
    #[must_use]
    pub fn into_kept(self) -> Option<Kept> {
        self.kept
    }

    /// Keep the answer of `round` if it is the best so far, a later one over
    /// an equal one, and say what goes back to the model. `None` ends the
    /// loop: nothing was found wrong, or the fixes have run out.
    pub fn weigh(
        &mut self,
        req: &Request,
        round: usize,
        attempt: Attempt,
        findings: Vec<String>,
    ) -> Option<Repair> {
        let better = self.kept.as_ref().is_none_or(|kept| {
            attempt.rank(findings.len()) >= kept.attempt.rank(kept.findings.len())
        });
        let note = if attempt.answer().looped() {
            Some(req.kind().loop_note())
        } else if findings.is_empty() {
            None
        } else {
            Some(req.kind().repair_note(&findings, req.prompt()))
        };
        let answer = attempt.answer().text().clone();
        if better {
            self.kept = Some(Kept { attempt, findings });
        }
        // A widget answer that made no widget at all rarely does better a
        // second time; nothing found wrong needs no fix.
        note.filter(|_| round != req.kind().fixes())
            .map(|note| Repair::new(answer, note))
    }
}
