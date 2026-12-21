//! Running a found action by its `runs.using`: JavaScript on the runner's
//! node, a composite's own steps, or a container.

use super::super::sandbox::Exit;
use super::uses::Action;
use super::{text, Engine, Post, StepResult};
use crate::ci::expr::{self, Scope};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::time::Duration;

impl Engine<'_, '_> {
    pub(super) fn step_cwd(&self, step: &Value, defaults: &Value, scope: &Scope) -> String {
        let inside_ws = self.job.sandbox.inside().workspace.clone();
        let wd = step
            .get("working-directory")
            .or_else(|| defaults.pointer("/run/working-directory"))
            .map(|v| expr::interpolate(&expr::to_text(v), scope).unwrap_or_default());
        match wd {
            Some(d) if d.starts_with('/') => d,
            Some(d) if !d.is_empty() => format!("{inside_ws}/{d}"),
            _ => inside_ws.clone(),
        }
    }

    /// Run `argv`, then the step's result from its exit and outputs.
    pub(super) fn exec_finish(
        &mut self,
        argv: &[String],
        env: &BTreeMap<String, String>,
        cwd: &str,
        timeout: Duration,
        image: Option<(&str, Option<&str>)>,
        state: &mut Map<String, Value>,
    ) -> StepResult {
        let mut outputs = Map::new();
        match self.exec(argv, env, cwd, timeout, image, (&mut outputs, state)) {
            Ok(exit) => self.finish(exit, outputs),
            Err(err) => {
                self.log(&format!("##[error]{err}"));
                StepResult::of("failure")
            }
        }
    }

    /// `pre`, `main`, and `post` queued for the end of the job.
    pub(super) fn node_action(&mut self, action: Action<'_>) -> StepResult {
        let runs = action.manifest.get("runs").cloned().unwrap_or(Value::Null);
        let Some(node) = self.job.sandbox.node() else {
            self.log("##[error]JavaScript actions need node, and this runner has none.");
            return StepResult::of("failure");
        };
        let (env, cwd, timeout) = (&action.env, action.cwd, action.timeout);
        let mut state = Map::new();
        if let Some(pre) = runs.get("pre").map(expr::to_text) {
            let argv = vec![node.clone(), format!("{}/{pre}", action.inside_dir)];
            match self.exec(
                &argv,
                env,
                cwd,
                timeout,
                None,
                (&mut Map::new(), &mut state),
            ) {
                Ok(Exit::Code(0)) => {}
                Ok(exit) => return self.finish(exit, Map::new()),
                Err(err) => {
                    self.log(&format!("##[error]{err}"));
                    return StepResult::of("failure");
                }
            }
        }
        let main = text(runs.get("main"));
        let argv = vec![node.clone(), format!("{}/{main}", action.inside_dir)];
        let result = self.exec_finish(&argv, env, cwd, timeout, None, &mut state);
        if let Some(post) = runs.get("post").map(expr::to_text) {
            self.posts.push(Post {
                name: format!("Post {}", action.uses),
                argv: vec![node, format!("{}/{post}", action.inside_dir)],
                env: action.env,
                condition: runs
                    .get("post-if")
                    .map_or_else(|| "always()".into(), expr::to_text),
                state,
            });
        }
        result
    }

    /// The action's steps, then its `outputs` from theirs.
    pub(super) fn composite_action(&mut self, action: Action<'_>) -> StepResult {
        let list = action
            .manifest
            .pointer("/runs/steps")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let mut ctx = action.ctx.clone();
        ctx.insert("inputs".into(), Value::Object(action.inputs));
        let mut inner = Map::new();
        let mut outer_env = action.env;
        outer_env.retain(|name, _| !name.starts_with("INPUT_"));
        let failed = self.run_steps(&list, &ctx, &outer_env, &json!({}), &mut inner, true);
        ctx.insert("steps".into(), Value::Object(inner));
        let scope = Scope::new(&ctx);
        let mut done = StepResult::of(if failed { "failure" } else { "success" });
        if let Some(declared) = action.manifest.get("outputs").and_then(Value::as_object) {
            for (name, spec) in declared {
                let value = spec.get("value").map_or_default(|value| {
                    expr::interpolate(&expr::to_text(value), &scope).unwrap_or_default()
                });
                done.outputs.insert(name.clone(), json!(value));
            }
        }
        done
    }

    /// The action's image, built from its Dockerfile unless it names one.
    pub(super) fn docker_action(&mut self, action: Action<'_>) -> StepResult {
        let runs = action.manifest.get("runs").cloned().unwrap_or(Value::Null);
        let image = text(runs.get("image"));
        let image = if let Some(named) = image.strip_prefix("docker://") {
            named.to_string()
        } else {
            let mut out = |line: &str| (self.job.log)(line);
            match self
                .job
                .sandbox
                .build_image(&action.host_dir, &image, &mut out)
            {
                Ok(tag) => tag,
                Err(err) => {
                    self.log(&format!("##[error]{err:#}"));
                    return StepResult::of("failure");
                }
            }
        };
        let mut ctx = action.ctx.clone();
        ctx.insert("inputs".into(), Value::Object(action.inputs));
        let scope = Scope::new(&ctx);
        let fill =
            |value: &Value| expr::interpolate(&expr::to_text(value), &scope).unwrap_or_default();
        let args: Vec<String> = runs
            .get("args")
            .and_then(Value::as_array)
            .map_or_default(|list| list.iter().map(fill).collect());
        let mut env = action.env;
        if let Some(Value::Object(extra)) = runs.get("env") {
            for (name, value) in extra {
                env.insert(name.clone(), fill(value));
            }
        }
        let entry = runs.get("entrypoint").map(expr::to_text);
        let workspace = self.job.sandbox.inside().workspace.clone();
        let image = Some((image.as_str(), entry.as_deref()));
        self.exec_finish(
            &args,
            &env,
            &workspace,
            action.timeout,
            image,
            &mut Map::new(),
        )
    }
}
