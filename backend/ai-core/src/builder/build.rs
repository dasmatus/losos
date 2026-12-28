//! One build, as the page sees it.

use alloc::string::String;
use alloc::vec::Vec;

use losos_widget::WidgetFile;
use serde::Serialize;
use serde_json::{json, Value};

use super::{Kind, Request, Step, StepKind, Trial};

/// How far a build is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Running,
    Done,
    Failed,
    Stopped,
}

/// Why a build produced no widget. A fixed set, so the page can say it in
/// the owner's language.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Fault {
    /// The answer had no `index.html` in it.
    NoWidget,
    /// The answer had no JSX code block in it.
    NoApp,
    /// It had files the box would not keep: badly named, too many, too large.
    Unusable,
    /// The model did not answer.
    Upstream,
    /// Ollama would not load the model: the box has too little free memory.
    Memory,
}

impl Fault {
    /// The fault behind an error. Ollama says "model requires more system
    /// memory (…) than is available (…)" when the box has too little free.
    #[must_use]
    pub fn of_failure(error: &str) -> Fault {
        if error.contains("memory") {
            Fault::Memory
        } else {
            Fault::Upstream
        }
    }
}

/// One build, as the page sees it.
#[derive(Debug, Clone, PartialEq, Serialize, losos_fields::Fields)]
#[fields(
    get(
        id,
        finished_at,
        lines,
        files,
        code,
        problems,
        notes,
        fixing,
        steps,
        trial
    ),
    copy(status, fault),
    set(
        status,
        finished_at,
        lines,
        fault,
        at_limit,
        files,
        name,
        code,
        notes,
        fixing,
        trial
    ),
    edit(problems)
)]
pub struct Build {
    id: String,
    kind: Kind,
    status: Status,
    prompt: String,
    /// Whether the owner asked to change a widget rather than start one.
    revision: bool,
    created_at: u64,
    finished_at: Option<u64>,
    /// Lines of the answer written so far.
    lines: u32,
    fault: Option<Fault>,
    /// The answer ran into `Limit::AnswerTokens`; the widget may be
    /// unfinished.
    at_limit: bool,
    files: Option<Vec<WidgetFile>>,
    /// The name the model gave an app.
    name: Option<String>,
    /// An app compiled for the frame, so the page can show it before it is
    /// saved. `None` for a widget, or an app that does not compile.
    code: Option<String>,
    /// What the checks still find wrong with what was made, as sentences.
    problems: Vec<String>,
    /// What the model says it made.
    notes: Option<String>,
    /// The model is writing again, fixing what was found wrong.
    fixing: bool,
    /// What the build has done so far, in order.
    steps: Vec<Step>,
    /// An app the page is asked to try now.
    trial: Option<Trial>,
}

impl Build {
    /// A build of `req` that starts at `now`.
    #[must_use]
    pub fn new(id: String, req: &Request, now: u64) -> Build {
        Build {
            id,
            kind: req.kind(),
            status: Status::Running,
            prompt: req.prompt().clone(),
            revision: req.base().is_some(),
            created_at: now,
            finished_at: None,
            lines: 0,
            fault: None,
            at_limit: false,
            files: None,
            name: None,
            code: None,
            problems: Vec::new(),
            notes: None,
            fixing: false,
            steps: Vec::new(),
            trial: None,
        }
    }

    /// Start a step at `now`; a write or a fix starts its answer at no lines.
    pub fn begin(&mut self, kind: StepKind, now: u64) {
        self.steps.push(Step::new(kind, now));
        if matches!(kind, StepKind::Write | StepKind::Fix) {
            self.fixing = kind == StepKind::Fix;
            self.lines = 0;
        }
    }

    /// End the step under way with what it found.
    pub fn end(&mut self, problems: &[String], shown: Vec<String>, skipped: bool) {
        if let Some(step) = self.steps.last_mut() {
            step.set_running(false);
            step.set_problems(problems.to_vec());
            step.set_shown(shown);
            step.set_skipped(skipped);
        }
    }

    /// Ask the page to try `trial`, and show the app meanwhile.
    pub fn ask(&mut self, trial: Trial) {
        self.code = Some(trial.code().clone());
        self.trial = Some(trial);
    }

    /// The build without its files, for the list.
    #[must_use]
    pub fn summary(&self) -> Value {
        json!({
            "id": self.id,
            "kind": self.kind,
            "status": self.status,
            "prompt": self.prompt,
            "revision": self.revision,
            "created_at": self.created_at,
            "finished_at": self.finished_at,
            "lines": self.lines,
            "fixing": self.fixing,
            "steps": self.steps.len(),
            "fault": self.fault,
            "has_source": self.files.is_some(),
        })
    }
}
