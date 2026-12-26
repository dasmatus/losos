//! `actions/upload-artifact` and `download-artifact`: build outputs go
//! with the run ([`super::super::artifacts`]), not to GitHub.

use super::{Engine, StepResult};
use crate::ci::runner::artifacts::Transfer;
use losos_ci_core::runner::transfer::{Download, Upload};
use losos_states::State;
use serde_json::{Map, Value};

impl Engine<'_, '_> {
    pub(super) fn transfer(&self) -> Transfer<'_> {
        Transfer {
            dirs: self.job.dirs,
            inside_workspace: &self.job.sandbox.inside().workspace,
        }
    }

    pub(super) fn upload_artifact(&mut self, with: &Map<String, Value>) -> StepResult {
        let upload = Upload::of(with);
        let packed = self.transfer().pack(&upload.paths, upload.missing);
        let kept = packed.and_then(|data| match data {
            Some(data) => (self.job.keep)(&upload.name, &data).map(|()| Some(data.len())),
            None => Ok(None),
        });
        let done = kept.map(|size| upload.said(size));
        self.report(done, upload.outputs())
    }

    pub(super) fn download_artifact(&mut self, with: &Map<String, Value>) -> StepResult {
        let download = Download::of(with);
        let unpacked = self.transfer().unpack(&download.name, &download.dest);
        let done = unpacked.map(|names| Some(format!("Downloaded {}.", names.join(", "))));
        let outputs = download.outputs(&self.job.sandbox.inside().workspace);
        self.report(done, outputs)
    }

    /// The step's result, with what it did or why it failed in the log.
    fn report(
        &mut self,
        done: anyhow::Result<Option<String>>,
        outputs: Map<String, Value>,
    ) -> StepResult {
        let outcome = match done {
            Ok(said) => {
                if let Some(said) = said {
                    self.log(&said);
                }
                State::Success
            }
            Err(e) => {
                self.log(&format!("##[error]{e:#}"));
                State::Failure
            }
        };
        StepResult { outcome, outputs }
    }
}
