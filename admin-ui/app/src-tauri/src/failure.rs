//! What the web view is told when something does not work.

use losos::problem::Problem;
use serde::Serialize;

/// A refusal, as the webview sees it (src/native/glue.ts `Problem`).
#[derive(Debug, Clone, Serialize)]
pub(crate) struct Failure {
    pub(crate) code: String,
    pub(crate) message: String,
    pub(crate) help: Option<String>,
}

impl From<Problem> for Failure {
    fn from(problem: Problem) -> Failure {
        Failure {
            code: problem.code.to_string(),
            message: problem.message,
            help: problem.help,
        }
    }
}

impl Failure {
    pub(crate) fn new(code: &str, message: impl Into<String>) -> Failure {
        Failure {
            code: code.to_string(),
            message: message.into(),
            help: None,
        }
    }
}

#[cfg(test)]
mod tests;
