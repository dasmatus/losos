//! The best answer put on its build.

use super::{Build, Ending, Kept, Status};

impl Build {
    /// Put the best answer on the build, which ends it.
    pub(crate) fn keep(&mut self, kept: Kept) -> Ending {
        let (attempt, findings) = kept.into_parts();
        self.set_at_limit(attempt.answer().at_limit() || attempt.answer().looped());
        self.set_notes(attempt.parsed().summary().clone());
        self.set_name(attempt.parsed().name().clone());
        match attempt.into_made() {
            Ok(work) => {
                self.set_status(Status::Done);
                self.set_files(Some(work.files().clone()));
                self.set_code(work.into_code());
                self.problems_mut().clone_from(&findings);
                Ending::Done(findings)
            }
            Err(fault) => {
                self.set_status(Status::Failed);
                self.set_fault(Some(fault));
                self.set_code(None);
                Ending::Nothing(fault)
            }
        }
    }
}
