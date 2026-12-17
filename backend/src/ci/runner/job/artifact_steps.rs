//! `actions/upload-artifact` and `download-artifact`: build outputs go
//! with the run ([`super::super::artifacts`]), not to GitHub.

use super::{Engine, StepResult};
use crate::ci::expr;
use crate::ci::runner::artifacts::{Missing, Transfer};
use serde_json::{json, Map, Value};

impl Engine<'_, '_> {
    pub(super) fn transfer(&self) -> Transfer<'_> {
        Transfer {
            dirs: self.job.dirs,
            inside_workspace: &self.job.sandbox.inside().workspace,
        }
    }

    pub(super) fn upload_artifact(&mut self, with: &Map<String, Value>) -> StepResult {
        let get = |k: &str| with.get(k).map(expr::to_text).unwrap_or_default();
        let name = match get("name") {
            n if n.is_empty() => "artifact".to_string(),
            n => n,
        };
        let missing = Missing::parse(&get("if-no-files-found"));
        let packed = self.transfer().pack(&get("path"), missing);
        let kept = packed.and_then(|data| match data {
            Some(data) => (self.job.keep)(&name, &data).map(|()| Some(data.len())),
            None => Ok(None),
        });
        let outcome = match kept {
            Ok(Some(size)) => {
                self.log(&format!(
                    "Uploaded {name} ({size} bytes gzipped); the run keeps it."
                ));
                "success"
            }
            Ok(None) if missing == Missing::Ignore => "success",
            Ok(None) => {
                self.log(&format!(
                    "##[warning]No files were found for {name}; nothing was uploaded."
                ));
                "success"
            }
            Err(e) => {
                self.log(&format!("##[error]{e:#}"));
                "failure"
            }
        };
        let mut outputs = Map::new();
        outputs.insert("artifact-name".into(), json!(name));
        StepResult { outcome, outputs }
    }

    pub(super) fn download_artifact(&mut self, with: &Map<String, Value>) -> StepResult {
        let get = |k: &str| with.get(k).map(expr::to_text).unwrap_or_default();
        let dest = get("path");
        let outcome = match self.transfer().unpack(&get("name"), &dest) {
            Ok(names) => {
                self.log(&format!("Downloaded {}.", names.join(", ")));
                "success"
            }
            Err(e) => {
                self.log(&format!("##[error]{e:#}"));
                "failure"
            }
        };
        let mut outputs = Map::new();
        let at = if dest.is_empty() {
            self.job.sandbox.inside().workspace.clone()
        } else {
            dest
        };
        outputs.insert("download-path".into(), json!(at));
        StepResult { outcome, outputs }
    }
}
