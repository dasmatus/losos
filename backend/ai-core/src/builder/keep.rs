//! The best answer put on its build.

use super::{Build, Ending, Kept, Status};

impl Build {
    /// Put the best answer on the build, which ends it.
    pub(crate) fn keep(&mut self, kept: Kept) -> Ending {
        let Kept { attempt, findings } = kept;
        self.at_limit = attempt.answer.at_limit || attempt.answer.looped;
        self.notes = attempt.parsed.summary;
        self.name = attempt.parsed.name;
        match attempt.made {
            Ok(work) => {
                self.status = Status::Done;
                self.files = Some(work.files);
                self.code = work.code;
                self.problems.clone_from(&findings);
                Ending::Done(findings)
            }
            Err(fault) => {
                self.status = Status::Failed;
                self.fault = Some(fault);
                self.code = None;
                Ending::Nothing(fault)
            }
        }
    }
}
