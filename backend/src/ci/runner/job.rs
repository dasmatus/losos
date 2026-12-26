//! One job's steps, the way GitHub's runner does them: `run:` scripts in
//! the job's shell, `uses:` actions (JavaScript, composite and container
//! ones, from the repository, from GitHub or `docker://`), `if:` with the
//! status functions, `env`, `with`, step outputs, `continue-on-error`,
//! `timeout-minutes`, the file commands and the workflow commands, post
//! steps, and the job's `outputs` at the end.
//!
//! Actions that need GitHub's services are answered here: `actions/checkout`
//! (the files are there), `actions/cache` (no cache: it says so), artifacts, nix-build.
mod artifact_steps;
mod nix_build;

pub use losos_ci_core::runner::outcome::Outcome;

use super::beneath::Beneath;
use super::commands::{self, Command, Masks, Pairs};
use super::sandbox::{Dirs, Exec, Exit, Sandbox};
use losos_ci_core::expr::{Loose, Scope};
use losos_ci_core::runner::contexts::Contexts;
use losos_ci_core::runner::hashing::HashPatterns;
use losos_ci_core::runner::outcome::Post;
use losos_ci_core::runner::recipe::Request;
use losos_ci_core::runner::shell::Shell;
use losos_ci_core::runner::step::{Step, StepResult};
use losos_states::State;
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Fetch `owner/repo` at `ref` from GitHub into a directory.
pub type Fetch<'a> = &'a dyn Fn(&str, &str) -> anyhow::Result<Vec<u8>>;

pub struct Job<'a> {
    pub payload: &'a Value,
    pub dirs: &'a Dirs,
    /// This box's name, `runner.name`.
    pub runner_name: &'a str,
    pub sandbox: &'a mut dyn Sandbox,
    pub fetch: Fetch<'a>,
    /// pm, for `uses: losos-project/pm`.
    pub pm: Option<&'a super::pm::Tool>,
    /// Keeps an artifact with the run: its name and gzipped tar.
    pub keep: &'a dyn Fn(&str, &[u8]) -> anyhow::Result<()>,
    pub stop: &'a dyn Fn() -> bool,
    pub log: &'a mut dyn FnMut(&str),
}

struct Engine<'j, 'a> {
    job: &'j mut Job<'a>,
    /// `$GITHUB_ENV` so far.
    env: BTreeMap<String, String>,
    /// `$GITHUB_PATH` so far, newest first.
    path: Vec<String>,
    masks: Masks,
    failed: bool,
    posts: Vec<Post>,
    counter: u32,
    parser: commands::Parser,
}

/// GitHub's `hashFiles`: SHA-256 over the SHA-256 of each matching file,
/// in path order; empty when nothing matches.
fn hash_files(workspace: &Path, patterns: &[String]) -> String {
    let mut files: Vec<(String, PathBuf)> = walkdir::WalkDir::new(workspace)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_file())
        .filter_map(|e| {
            let rel = e
                .path()
                .strip_prefix(workspace)
                .ok()?
                .to_string_lossy()
                .into_owned();
            Some((rel, e.path().to_path_buf()))
        })
        .filter(|(rel, _)| HashPatterns(patterns).take(rel))
        .collect();
    if files.is_empty() {
        return String::new();
    }
    files.sort();
    let mut all = ring::digest::Context::new(&ring::digest::SHA256);
    for (_, path) in files {
        if let Ok(bytes) = Beneath::new(workspace).read(&path) {
            all.update(ring::digest::digest(&ring::digest::SHA256, &bytes).as_ref());
        }
    }
    all.finish()
        .as_ref()
        .iter()
        .fold(String::new(), |mut out, b| {
            let _ = write!(out, "{b:02x}");
            out
        })
}

/// `name<<DELIMITER` pairs and plain ones, from a file command's file.
fn read_pairs(jail: &Beneath, path: &Path, log: &mut dyn FnMut(&str)) -> Vec<(String, String)> {
    let text = jail.read_to_string(path).unwrap_or_default();
    match Pairs::parse(&text) {
        Ok(pairs) => pairs,
        Err(e) => {
            log(&format!("##[error]{}: {e}", path.display()));
            Vec::new()
        }
    }
}

impl Engine<'_, '_> {
    fn log(&mut self, line: &str) {
        let masked = self.masks.hide(line);
        (self.job.log)(&masked);
    }

    fn file(&self, name: &str) -> (PathBuf, String) {
        (
            self.job.dirs.temp.join(name),
            format!("{}/{name}", self.job.sandbox.inside().temp),
        )
    }

    fn contexts(&self) -> Contexts<'_> {
        Contexts {
            payload: self.job.payload,
            runner_name: self.job.runner_name,
            inside: self.job.sandbox.inside(),
        }
    }

    fn path_value(&self) -> String {
        let mut parts = self.path.clone();
        parts.push(self.job.sandbox.base_path());
        parts.join(":")
    }

    /// Run a program for a step, read its workflow and file commands.
    /// `kept` is where the step's outputs and saved state go.
    fn exec(
        &mut self,
        argv: &[String],
        env: &BTreeMap<String, String>,
        cwd: &str,
        timeout: Duration,
        image: Option<(&str, Option<&str>)>,
        kept: (&mut Map<String, Value>, &mut Map<String, Value>),
    ) -> Result<Exit, String> {
        let (outputs, state) = kept;
        self.counter += 1;
        let n = self.counter;
        let (env_host, env_in) = self.file(&format!("_env_{n}"));
        let (out_host, out_in) = self.file(&format!("_output_{n}"));
        let (path_host, path_in) = self.file(&format!("_path_{n}"));
        let (state_host, state_in) = self.file(&format!("_state_{n}"));
        let (sum_host, sum_in) = self.file(&format!("_summary_{n}"));
        for p in [&env_host, &out_host, &path_host, &state_host, &sum_host] {
            self.job
                .dirs
                .beneath()
                .write(p, b"")
                .map_err(|e| e.to_string())?;
        }
        let mut env = env.clone();
        env.insert("GITHUB_ENV".into(), env_in);
        env.insert("GITHUB_OUTPUT".into(), out_in);
        env.insert("GITHUB_PATH".into(), path_in);
        env.insert("GITHUB_STATE".into(), state_in);
        env.insert("GITHUB_STEP_SUMMARY".into(), sum_in);
        env.entry("PATH".into())
            .or_insert_with(|| self.path_value());

        let mut lines: Vec<Command> = Vec::new();
        let exit = {
            let parser = &mut self.parser;
            let masks = &mut self.masks;
            let log = &mut self.job.log;
            let mut handle = |line: &str| {
                let c = parser.line(line);
                if let Some(said) = c.log_line(masks) {
                    (log)(&said);
                }
                lines.push(c);
            };
            let e = Exec {
                argv,
                env: &env,
                cwd,
                timeout,
            };
            let stop = self.job.stop;
            match image {
                Some((img, entry)) => self
                    .job
                    .sandbox
                    .run_image(img, entry, &e, stop, &mut handle),
                None => self.job.sandbox.exec(&e, stop, &mut handle),
            }
            .map_err(|e| format!("{e:#}"))?
        };
        for c in lines {
            match c {
                Command::Output(k, v) => {
                    outputs.insert(k, json!(v));
                }
                Command::State(k, v) => {
                    state.insert(k, json!(v));
                }
                _ => {}
            }
        }
        let (jail, mut log) = (self.job.dirs.beneath(), |l: &str| (self.job.log)(l));
        for (k, v) in read_pairs(&jail, &env_host, &mut log) {
            if Pairs::may_set(&k, &v) {
                self.env.insert(k, v);
            }
        }
        for (k, v) in read_pairs(&jail, &out_host, &mut log) {
            outputs.insert(k, json!(v));
        }
        for (k, v) in read_pairs(&jail, &state_host, &mut log) {
            state.insert(k, json!(v));
        }
        self.take_path_and_summary(&path_host, &sum_host);
        Ok(exit)
    }

    /// `$GITHUB_PATH`'s new entries, first in the path, and the step's
    /// summary into the log.
    fn take_path_and_summary(&mut self, path_host: &Path, sum_host: &Path) {
        let jail = self.job.dirs.beneath();
        let added = jail.read_to_string(path_host).unwrap_or_default();
        for entry in Pairs::path_entries(&added) {
            self.path.insert(0, entry.to_string());
        }
        let summary = jail.read_to_string(sum_host).unwrap_or_default();
        if !summary.trim().is_empty() {
            self.log("##[group]Step summary");
            for line in summary.lines() {
                self.log(line);
            }
            self.log("##[endgroup]");
        }
    }

    /// The steps of the job or of a composite action. `steps` is the
    /// `steps` context they fill.
    fn run_steps(
        &mut self,
        list: &[Value],
        ctx: &Map<String, Value>,
        outer_env: &BTreeMap<String, String>,
        defaults: &Value,
        steps: &mut Map<String, Value>,
        composite: bool,
    ) -> bool {
        let mut failed = false;
        for (i, raw) in list.iter().enumerate() {
            let step = Step(raw);
            let id = step.id(i);
            let mut c = ctx.clone();
            c.insert("steps".into(), Value::Object(steps.clone()));
            if !composite {
                c.insert("job".into(), Contexts::job(self.failed));
            }
            let any_failed = failed || (!composite && self.failed);
            let workspace = self.job.dirs.workspace.clone();
            let hasher = move |p: &[String]| hash_files(&workspace, p);
            let before = Scope {
                failed: any_failed,
                cancelled: (self.job.stop)(),
                hash_files: Some(&hasher),
                ..Scope::new(&c)
            };
            let env = match step.env(outer_env, &self.env, &before) {
                Ok(e) => e,
                Err(why) => {
                    self.log(&format!("##[error]{why}"));
                    failed = true;
                    steps.insert(id, StepResult::of(State::Failure).context(State::Failure));
                    continue;
                }
            };
            c.insert("env".into(), json!(env));
            let scope = Scope {
                failed: any_failed,
                cancelled: (self.job.stop)(),
                hash_files: Some(&hasher),
                ..Scope::new(&c)
            };
            let name = step.title(i, &scope);
            let run_it = match step.runs(&scope) {
                Ok(b) => b,
                Err(e) => {
                    self.log(&format!("##[error]{name}: if: {e}"));
                    false
                }
            };
            self.log(&format!("##[group]{name}"));
            if !run_it {
                self.log("##[skipped]");
                self.log("##[endgroup]");
                steps.insert(id, StepResult::of(State::Skipped).context(State::Skipped));
                continue;
            }
            let started = std::time::Instant::now();
            let result = self.run_step(step, &env, defaults, &scope);
            let conclusion = result.conclusion(step.may_fail(&scope));
            self.log(&format!(
                "##[result]{} {}s",
                result.outcome,
                started.elapsed().as_secs()
            ));
            self.log("##[endgroup]");
            if conclusion == State::Failure {
                failed = true;
                self.failed |= !composite;
            }
            steps.insert(id, result.context(conclusion));
        }
        failed
    }

    /// One step, by its `run:` or its `uses:`.
    fn run_step(
        &mut self,
        step: Step<'_>,
        env: &BTreeMap<String, String>,
        defaults: &Value,
        scope: &Scope<'_>,
    ) -> StepResult {
        let timeout = step.timeout(scope);
        let workspace = &self.job.sandbox.inside().workspace;
        let cwd = step.cwd(workspace, defaults, scope);
        if let Some(run) = step.0.get("run") {
            let shell = Shell::asked(step.0, defaults, scope);
            let ran = scope
                .interpolate(&Loose::to_text(run))
                .map_err(|e| format!("run: {e}"))
                .and_then(|script| self.run_script(&script, &shell, env, &cwd, timeout));
            return self.or_failure(ran);
        }
        let Some(uses) = step.0.get("uses").map(Loose::to_text) else {
            return self.or_failure(Err("A step has run: or uses:.".into()));
        };
        match step.with(scope) {
            Ok(with) => self.uses(&uses, &with, scope.contexts, env, &cwd, timeout),
            Err(e) => self.or_failure(Err(format!("with: {e}"))),
        }
    }

    /// What was done, or the failure with its reason in the log.
    fn or_failure(&mut self, done: Result<StepResult, String>) -> StepResult {
        done.unwrap_or_else(|why| {
            self.log(&format!("##[error]{why}"));
            StepResult::of(State::Failure)
        })
    }

    /// A `run:` script, written to the job's folder and given to its shell.
    fn run_script(
        &mut self,
        script: &str,
        shell: &str,
        env: &BTreeMap<String, String>,
        cwd: &str,
        timeout: Duration,
    ) -> Result<StepResult, String> {
        let shell = Shell::named(shell)?;
        self.counter += 1;
        let file = format!("_step_{}.{}", self.counter, shell.extension);
        let (host, inside) = self.file(&file);
        let written = self.job.dirs.beneath().write(&host, script.as_bytes());
        written.map_err(|e| e.to_string())?;
        for l in script.lines() {
            self.log(&format!("##[command]{l}"));
        }
        let (mut outputs, mut state) = (Map::new(), Map::new());
        let kept = (&mut outputs, &mut state);
        let code = self.exec(&shell.argv(&inside), env, cwd, timeout, None, kept)?;
        Ok(self.finish(code, outputs))
    }

    /// `uses: losos-project/pm`: build (or explain) a signed pm recipe from
    /// the workspace with pm itself, in pm's jail, on this box as the shared
    /// user. `archive` is the package it made, inside the workspace.
    fn pm_recipe(&mut self, with: &Map<String, Value>, timeout: Duration) -> StepResult {
        let Some(tool) = self.job.pm else {
            self.log("##[error]pm is not on this runner.");
            return StepResult::of(State::Failure);
        };
        let request = Request::of(with);
        let recipe = super::pm::Recipe {
            tool,
            dirs: self.job.dirs,
            request: &request,
        };
        let stop = self.job.stop;
        let ran = {
            let masks = &self.masks;
            let log = &mut self.job.log;
            let mut out = |l: &str| (log)(&masks.hide(l));
            recipe.run(timeout, stop, &mut out)
        };
        match ran {
            Ok((exit, made)) => {
                let mut outputs = Map::new();
                if let Some(first) = made.first() {
                    let inside = format!("{}/{first}", self.job.sandbox.inside().workspace);
                    self.log(&format!("Packaged {inside}"));
                    outputs.insert("archive".into(), json!(inside));
                }
                self.finish(exit, outputs)
            }
            Err(e) => self.or_failure(Err(format!("{e:#}"))),
        }
    }

    fn finish(&mut self, exit: Exit, outputs: Map<String, Value>) -> StepResult {
        if let Some(why) = exit.complaint() {
            self.log(&why);
        }
        StepResult {
            outcome: exit.outcome(),
            outputs,
        }
    }
}

/// Run the job. The workspace already holds the commit's files.
pub fn run(job: &mut Job<'_>) -> Outcome {
    let mut e = Engine {
        job,
        env: BTreeMap::new(),
        path: Vec::new(),
        masks: Masks::default(),
        failed: false,
        posts: Vec::new(),
        counter: 0,
        parser: commands::Parser::default(),
    };
    let github = e.contexts().github();
    let _ = e.job.dirs.beneath().write(
        &e.job.dirs.temp.join("_event.json"),
        &serde_json::to_vec_pretty(github.get("event").unwrap_or(&json!({}))).unwrap_or_default(),
    );
    let ctx = e.contexts().base(e.failed);

    // The job's env: the workflow's and the job's, interpolated once.
    let mut env = e.contexts().default_env();
    let wrong = e.contexts().add_job_env(&mut env, &Scope::new(&ctx));
    for why in wrong {
        e.log(&format!("##[error]{why}"));
        e.failed = true;
    }
    let defaults = e.job.payload.get("defaults").cloned().unwrap_or(json!({}));
    let list = e
        .job
        .payload
        .get("steps")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut steps = Map::new();
    if !e.failed {
        e.run_steps(&list, &ctx, &env, &defaults, &mut steps, false);
    }

    // Post steps, last first.
    let posts = std::mem::take(&mut e.posts);
    for post in posts.into_iter().rev() {
        let mut c = ctx.clone();
        c.insert("steps".into(), Value::Object(steps.clone()));
        let scope = Scope {
            failed: e.failed,
            cancelled: (e.job.stop)(),
            ..Scope::new(&c)
        };
        if !post.runs(&scope) {
            continue;
        }
        e.log(&format!("##[group]{}", post.name));
        let ws = e.job.sandbox.inside().workspace.clone();
        let mut state = Map::new();
        let exit = e.exec(
            &post.argv,
            &post.full_env(),
            &ws,
            Duration::from_secs(3600),
            None,
            (&mut Map::new(), &mut state),
        );
        if !matches!(exit, Ok(Exit::Code(0))) {
            e.log("##[warning]The post step did not succeed.");
        }
        e.log("##[endgroup]");
    }

    // The job's outputs, from its steps.
    let mut c = ctx.clone();
    c.insert("steps".into(), Value::Object(steps));
    let scope = Scope::new(&c);
    let outputs = Outcome::outputs(e.job.payload, &scope, &e.masks);
    let state = Outcome::state((e.job.stop)(), e.failed);
    Outcome { state, outputs }
}

mod actions;
mod find;
mod uses;

/// Tells the tests' job directories apart.
#[cfg(test)]
static TEST_DIRS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

#[cfg(test)]
mod tests;
