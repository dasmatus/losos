//! `uses: losos/nix-build`: build one flake output with Nix in the job's
//! container and keep what it made as an artifact of the run, the way a
//! build service hands back its result. A `dockerTools` image is one file
//! (`result` is the tarball), so an image comes back ready for
//! `podman load`.

use super::{Engine, StepResult};
use crate::ci::runner::sandbox::Exit;
use losos_ci_core::artifact::Missing;
use losos_ci_core::runner::nix_build::Build;
use losos_states::State;
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::time::Duration;

impl Engine<'_, '_> {
    pub(super) fn nix_build(
        &mut self,
        with: &Map<String, Value>,
        env: &BTreeMap<String, String>,
        cwd: &str,
        timeout: Duration,
    ) -> StepResult {
        let failure = |outputs| StepResult {
            outcome: State::Failure,
            outputs,
        };
        let build = match Build::from(with) {
            Ok(b) => b,
            Err(e) => {
                self.log(&format!("##[error]{e}"));
                return failure(Map::new());
            }
        };
        self.log(&format!("Building {} with Nix.", build.installable));
        self.counter += 1;
        let (host, inside) = self.file(&format!("_nix_{}.sh", self.counter));
        let jail = self.job.dirs.beneath();
        if let Err(e) = jail.write(&host, build.script().as_bytes()) {
            self.log(&format!("##[error]{e}"));
            return failure(Map::new());
        }
        let argv = vec!["bash".into(), "--noprofile".into(), "--norc".into(), inside];
        let (mut outputs, mut state) = (Map::new(), Map::new());
        let exit = self.exec(&argv, env, cwd, timeout, None, (&mut outputs, &mut state));
        match exit {
            Ok(Exit::Code(0)) => {}
            Ok(other) => return self.finish(other, Map::new()),
            Err(e) => {
                self.log(&format!("##[error]{e}"));
                return failure(Map::new());
            }
        }
        let kept = self
            .transfer()
            .pack(&build.folder(), Missing::Error)
            .and_then(|data| {
                let data = data.unwrap_or_default();
                (self.job.keep)(&build.name, &data).map(|()| data.len())
            });
        match kept {
            Ok(size) => {
                self.log(&format!(
                    "Kept {} ({size} bytes gzipped) with the run.",
                    build.name
                ));
                let at = format!("{}/{}", self.job.sandbox.inside().workspace, build.folder());
                let mut outputs = Map::new();
                outputs.insert("artifact-name".into(), json!(build.name));
                outputs.insert("path".into(), json!(at));
                StepResult {
                    outcome: State::Success,
                    outputs,
                }
            }
            Err(e) => {
                self.log(&format!("##[error]{e:#}"));
                failure(Map::new())
            }
        }
    }
}
