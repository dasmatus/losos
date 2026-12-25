//! One answer of a build: what it makes, and what is wrong with it.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Reverse;

use losos_widget::WidgetFile;

use super::{Answer, Fault, Kind, Mistakes, Request, Streamed};

/// An app's source through the JSX compiler: the script, when it compiles,
/// and what was found wrong.
#[derive(Debug, Clone, PartialEq, Eq, Default, losos_fields::Fields)]
#[fields(new)]
pub struct Compiled {
    code: Option<String>,
    problems: Vec<String>,
}

/// What an answer makes: its files, the app compiled when it is one, and
/// what the checks found wrong with it.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(files, code), take(files, code))]
pub struct Work {
    files: Vec<WidgetFile>,
    code: Option<String>,
    problems: Vec<String>,
}

/// One answer, read and checked.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, take(made))]
pub struct Attempt {
    answer: Streamed,
    parsed: Answer,
    /// What it makes, or why it makes nothing.
    made: Result<Work, Fault>,
}

impl Attempt {
    /// Read `answer` and check what it makes; `compile` is the JSX compiler,
    /// asked only about an app.
    pub fn judge(
        kind: Kind,
        answer: Streamed,
        name_chars: usize,
        compile: impl FnOnce(&str) -> Compiled,
    ) -> Attempt {
        let parsed = Answer::parse(answer.text(), kind, name_chars);
        let made = match kind {
            Kind::Widget => parsed.widget().map(|files| {
                let problems = Mistakes::of(&files);
                Work {
                    files,
                    code: None,
                    problems,
                }
            }),
            Kind::App => parsed.app().map(|file| {
                let checked = compile(file.content());
                Work {
                    files: vec![file],
                    code: checked.code,
                    problems: checked.problems,
                }
            }),
        };
        Attempt {
            answer,
            parsed,
            made,
        }
    }

    /// What the check step finds wrong, the copied example included. An
    /// answer cut off for repeating itself is told that and nothing else.
    #[must_use]
    pub fn findings(&self, req: &Request) -> Vec<String> {
        match &self.made {
            _ if self.answer.looped() => Vec::new(),
            Ok(work) => {
                let mut found = work.problems.clone();
                let text: String = work
                    .files
                    .iter()
                    .map(|file| file.content().as_str())
                    .collect::<Vec<_>>()
                    .join("\n");
                if let Some(example) = req.kind().copied_example(&text, req.prompt()) {
                    found.push(req.kind().example_note(&example));
                }
                found
            }
            Err(Fault::NoApp) => vec![Kind::no_app_note()],
            Err(_) => Vec::new(),
        }
    }

    /// The compiled app the page is asked to try: one that passed the check.
    #[must_use]
    pub fn to_try(&self, findings: &[String]) -> Option<&str> {
        let passed = findings.is_empty() && !self.answer.looped();
        self.made
            .as_ref()
            .ok()
            .and_then(|work| work.code.as_deref())
            .filter(|_| passed)
    }

    /// How good an answer is: one that makes something over one that does
    /// not, one that compiles over one that does not, then fewer findings.
    pub(crate) fn rank(&self, findings: usize) -> (bool, bool, Reverse<usize>) {
        let (makes, compiles) = match &self.made {
            Ok(work) => {
                let is_app = work
                    .files
                    .iter()
                    .any(|file| *file.name() == Kind::App.source_file());
                (true, work.code.is_some() || !is_app)
            }
            Err(_) => (false, false),
        };
        (makes, compiles, Reverse(findings))
    }
}
