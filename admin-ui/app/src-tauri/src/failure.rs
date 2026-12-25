//! What the web view is told when something does not work.

use losos::problem::Problem;
use serde::Serialize;

/// A refusal, as the webview sees it (src/native/glue.ts `Problem`).
#[derive(Debug, Clone, Serialize, losos_fields::Fields)]
#[fields(get, take(help), build)]
pub(crate) struct Failure {
    code: String,
    message: String,
    help: Option<String>,
}

impl From<Problem> for Failure {
    fn from(problem: Problem) -> Failure {
        Failure {
            code: problem.code().to_string(),
            message: problem.message().clone(),
            help: problem.hint().map(str::to_string),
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
