//! A `uses:` step: a `docker://` image, one of GitHub's own services
//! answered here, or an action found, read and given its inputs.

use super::{Engine, StepResult};
use losos_ci_core::expr::{Loose, Scope};
use losos_ci_core::runner::action::{Inputs, Manifest, Using};
use losos_ci_core::runner::builtin::Builtin;
use losos_ci_core::runner::options::Words;
use losos_states::State;
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::Duration;

/// An action found and read, with what it runs with.
#[derive(losos_fields::Fields)]
#[fields(
    get(uses, host_dir, inside_dir, manifest, inputs, env, ctx, cwd),
    copy(timeout),
    take(inputs, env)
)]
pub(super) struct Action<'a> {
    uses: &'a str,
    host_dir: PathBuf,
    inside_dir: String,
    /// Its `action.yml`.
    manifest: Value,
    inputs: Map<String, Value>,
    env: BTreeMap<String, String>,
    ctx: &'a Map<String, Value>,
    cwd: &'a str,
    timeout: Duration,
}

impl Engine<'_, '_> {
    pub(super) fn uses(
        &mut self,
        uses: &str,
        with: &Map<String, Value>,
        ctx: &Map<String, Value>,
        env: &BTreeMap<String, String>,
        cwd: &str,
        timeout: Duration,
    ) -> StepResult {
        if let Some(image) = uses.strip_prefix("docker://") {
            return self.docker_uses(image, with, env, timeout);
        }
        if let Some(done) = self.builtin(uses, with, env, cwd, timeout) {
            return done;
        }
        let Some((host_dir, inside_dir)) = self.locate(uses) else {
            return StepResult::of(State::Failure);
        };
        let Some(manifest) = self.manifest(&host_dir, uses) else {
            return StepResult::of(State::Failure);
        };
        let (inputs, missing) = Inputs::collect(&manifest, with, &Scope::new(ctx));
        for name in missing {
            self.log(&format!(
                "##[warning]Input required and not supplied: {name}"
            ));
        }
        let env = Inputs::env(uses, &inside_dir, &inputs, env);
        let using = Manifest::new(&manifest).using();
        let action = Action {
            uses,
            host_dir,
            inside_dir,
            manifest,
            inputs,
            env,
            ctx,
            cwd,
            timeout,
        };
        match using {
            Ok(Using::Node) => self.node_action(&action),
            Ok(Using::Composite) => self.composite_action(&action),
            Ok(Using::Docker) => self.docker_action(&action),
            Err(other) => {
                self.or_failure(Err(format!("{uses}: runs.using {other} is not supported.")))
            }
        }
    }

    /// `uses: docker://image`, its `with` as `INPUT_` variables.
    fn docker_uses(
        &mut self,
        image: &str,
        with: &Map<String, Value>,
        env: &BTreeMap<String, String>,
        timeout: Duration,
    ) -> StepResult {
        let args = Words::split(&with.get("args").map_or_default(Loose::to_text));
        let entry = with.get("entrypoint").map(Loose::to_text);
        let env = Inputs::docker_env(with, env);
        let workspace = self.job.sandbox.inside().workspace().clone();
        let image = Some((image, entry.as_deref()));
        self.exec_finish(&args, &env, &workspace, timeout, image, &mut Map::new())
    }

    /// The actions that stand for GitHub's own services.
    fn builtin(
        &mut self,
        uses: &str,
        with: &Map<String, Value>,
        env: &BTreeMap<String, String>,
        cwd: &str,
        timeout: Duration,
    ) -> Option<StepResult> {
        Some(match Builtin::of(uses)? {
            Builtin::Checkout => {
                self.log(Builtin::checkout(with));
                StepResult::of(State::Success)
            }
            Builtin::Cache => {
                self.log("There is no cache store on the mesh, so nothing is restored or saved.");
                let mut done = StepResult::of(State::Success);
                done.outputs_mut()
                    .insert("cache-hit".into(), json!("false"));
                done
            }
            Builtin::UploadArtifact => self.upload_artifact(with),
            Builtin::DownloadArtifact => self.download_artifact(with),
            Builtin::PmRecipe => self.pm_recipe(with, timeout),
            Builtin::NixBuild => self.nix_build(with, env, cwd, timeout),
        })
    }
}
