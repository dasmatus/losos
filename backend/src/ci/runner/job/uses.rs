//! A `uses:` step: a `docker://` image, one of GitHub's own services
//! answered here, or an action found, read and given its inputs.

use super::super::sandbox::words;
use super::{input_var, text, Engine, StepResult};
use crate::ci::expr::{self, Scope};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::Duration;

/// An action found and read, with what it runs with.
pub(super) struct Action<'a> {
    pub(super) uses: &'a str,
    pub(super) host_dir: PathBuf,
    pub(super) inside_dir: String,
    /// Its `action.yml`.
    pub(super) manifest: Value,
    pub(super) inputs: Map<String, Value>,
    pub(super) env: BTreeMap<String, String>,
    pub(super) ctx: &'a Map<String, Value>,
    pub(super) cwd: &'a str,
    pub(super) timeout: Duration,
}

impl StepResult {
    pub(super) fn of(outcome: &'static str) -> StepResult {
        StepResult {
            outcome,
            outputs: Map::new(),
        }
    }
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
            return StepResult::of("failure");
        };
        let Some(manifest) = self.manifest(&host_dir, uses) else {
            return StepResult::of("failure");
        };
        let inputs = self.inputs(&manifest, with, ctx);
        let env = Self::action_env(uses, &inside_dir, &inputs, env);
        let using = text(manifest.get("runs").and_then(|runs| runs.get("using")));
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
        match using.to_ascii_lowercase().as_str() {
            node if node.starts_with("node") => self.node_action(action),
            "composite" => self.composite_action(action),
            "docker" => self.docker_action(action),
            other => {
                self.log(&format!(
                    "##[error]{uses}: runs.using {other} is not supported."
                ));
                StepResult::of("failure")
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
        let args = words(&text(with.get("args")));
        let entry = with.get("entrypoint").map(expr::to_text);
        let mut env = env.clone();
        for (name, value) in with {
            if name != "args" && name != "entrypoint" {
                env.insert(input_var(name), expr::to_text(value));
            }
        }
        let workspace = self.job.sandbox.inside().workspace.clone();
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
        let name = uses.split('@').next().unwrap_or("").to_ascii_lowercase();
        match name.as_str() {
            "actions/checkout" => {
                if with
                    .get("repository")
                    .is_some_and(|repo| !expr::to_text(repo).is_empty())
                {
                    self.log("##[warning]actions/checkout of another repository is not supported here; the job's own commit is in the workspace.");
                } else {
                    self.log("The commit's files are already in the workspace.");
                }
                Some(StepResult::of("success"))
            }
            "actions/cache" | "actions/cache/restore" | "actions/cache/save" => {
                self.log("There is no cache store on the mesh, so nothing is restored or saved.");
                let mut done = StepResult::of("success");
                done.outputs.insert("cache-hit".into(), json!("false"));
                Some(done)
            }
            "actions/upload-artifact" => Some(self.upload_artifact(with)),
            "actions/download-artifact" => Some(self.download_artifact(with)),
            "losos-project/pm" => Some(self.pm_recipe(with, timeout)),
            "losos/nix-build" => Some(self.nix_build(with, env, cwd, timeout)),
            _ => None,
        }
    }

    /// Inputs: what `with` says, else the action's defaults.
    fn inputs(
        &mut self,
        manifest: &Value,
        with: &Map<String, Value>,
        ctx: &Map<String, Value>,
    ) -> Map<String, Value> {
        let mut inputs = Map::new();
        let scope = Scope::new(ctx);
        if let Some(declared) = manifest.get("inputs").and_then(Value::as_object) {
            for (name, spec) in declared {
                let value = match (with.get(name), spec.get("default")) {
                    (Some(given), _) => expr::to_text(given),
                    (None, Some(default)) => {
                        expr::interpolate(&expr::to_text(default), &scope).unwrap_or_default()
                    }
                    (None, None) => {
                        if spec.get("required").is_some_and(expr::truthy) {
                            self.log(&format!(
                                "##[warning]Input required and not supplied: {name}"
                            ));
                        }
                        String::new()
                    }
                };
                inputs.insert(name.clone(), json!(value));
            }
        }
        for (name, value) in with {
            inputs
                .entry(name.clone())
                .or_insert_with(|| json!(expr::to_text(value)));
        }
        inputs
    }

    /// The step's environment with the inputs and `GITHUB_ACTION_*`.
    fn action_env(
        uses: &str,
        inside_dir: &str,
        inputs: &Map<String, Value>,
        env: &BTreeMap<String, String>,
    ) -> BTreeMap<String, String> {
        let mut env = env.clone();
        for (name, value) in inputs {
            env.insert(input_var(name), expr::to_text(value));
        }
        env.insert("GITHUB_ACTION_PATH".into(), inside_dir.to_string());
        let mut parts = uses.split('@');
        env.insert(
            "GITHUB_ACTION_REPOSITORY".into(),
            parts.next().unwrap_or("").into(),
        );
        env.insert(
            "GITHUB_ACTION_REF".into(),
            parts.next().unwrap_or("").into(),
        );
        env
    }
}
