//! Running a found action by its `runs.using`: JavaScript on the runner's
//! node, a composite's own steps, or a container.

use super::super::sandbox::Exit;
use super::uses::Action;
use super::{Engine, Post, StepResult};
use losos_ci_core::expr::Scope;
use losos_ci_core::runner::action::{Inputs, Manifest};
use losos_states::State;
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::time::Duration;

impl Engine<'_, '_> {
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
            Err(why) => self.or_failure(Err(why)),
        }
    }

    /// `pre`, `main`, and `post` queued for the end of the job.
    pub(super) fn node_action(&mut self, action: &Action<'_>) -> StepResult {
        let runs = Manifest::new(action.manifest());
        let Some(node) = self.job.sandbox.node() else {
            self.log("##[error]JavaScript actions need node, and this runner has none.");
            return StepResult::of(State::Failure);
        };
        let (env, cwd, timeout) = (action.env().clone(), action.cwd(), action.timeout());
        let mut state = Map::new();
        if let Some(pre) = runs.program("pre") {
            let argv = vec![node.clone(), format!("{}/{pre}", action.inside_dir())];
            match self.exec(
                &argv,
                &env,
                cwd,
                timeout,
                None,
                (&mut Map::new(), &mut state),
            ) {
                Ok(Exit::Code(0)) => {}
                Ok(exit) => return self.finish(exit, Map::new()),
                Err(why) => return self.or_failure(Err(why)),
            }
        }
        let main = runs.program("main").unwrap_or_default();
        let argv = vec![node.clone(), format!("{}/{main}", action.inside_dir())];
        let result = self.exec_finish(&argv, &env, cwd, timeout, None, &mut state);
        if let Some(post) = runs.program("post") {
            self.posts.push(
                Post::build()
                    .name(format!("Post {}", action.uses()))
                    .argv(vec![node, format!("{}/{post}", action.inside_dir())])
                    .env(env)
                    .condition(runs.post_condition())
                    .state(state)
                    .done(),
            );
        }
        result
    }

    /// The action's steps, then its `outputs` from theirs.
    pub(super) fn composite_action(&mut self, action: &Action<'_>) -> StepResult {
        let manifest = Manifest::new(action.manifest());
        let mut ctx = action.ctx().clone();
        ctx.insert("inputs".into(), Value::Object(action.inputs().clone()));
        let mut inner = Map::new();
        let mut outer_env = action.env().clone();
        Inputs::forget(&mut outer_env);
        let failed = self.run_steps(
            manifest.steps(),
            &ctx,
            &outer_env,
            &json!({}),
            &mut inner,
            true,
        );
        ctx.insert("steps".into(), Value::Object(inner));
        let scope = Scope::new(&ctx);
        StepResult::new(
            if failed {
                State::Failure
            } else {
                State::Success
            },
            manifest.outputs(&scope),
        )
    }

    /// The action's image, built from its Dockerfile unless it names one.
    pub(super) fn docker_action(&mut self, action: &Action<'_>) -> StepResult {
        let runs = Manifest::new(action.manifest());
        let image = runs.program("image").unwrap_or_default();
        let image = if let Some(named) = image.strip_prefix("docker://") {
            named.to_string()
        } else {
            let mut out = |line: &str| (self.job.log)(line);
            match self
                .job
                .sandbox
                .build_image(action.host_dir(), &image, &mut out)
            {
                Ok(tag) => tag,
                Err(err) => return self.or_failure(Err(format!("{err:#}"))),
            }
        };
        let mut ctx = action.ctx().clone();
        ctx.insert("inputs".into(), Value::Object(action.inputs().clone()));
        let scope = Scope::new(&ctx);
        let args = runs.args(&scope);
        let mut env = action.env().clone();
        runs.add_env(&mut env, &scope);
        let entry = runs.program("entrypoint");
        let workspace = self.job.sandbox.inside().workspace().clone();
        let image = Some((image.as_str(), entry.as_deref()));
        self.exec_finish(
            &args,
            &env,
            &workspace,
            action.timeout(),
            image,
            &mut Map::new(),
        )
    }
}
