//! GitHub Actions' expression language: what goes between `${{` and `}}`,
//! and the bare conditions of `if:`. The rules are GitHub's ("Evaluate
//! expressions in workflows and actions"). Values are JSON values; numbers
//! are doubles, as in GitHub.

mod eval;
mod functions;
mod lex;
mod loose;
mod node;
mod parse;
mod template;
#[cfg(test)]
mod tests;

pub use loose::Loose;

use alloc::string::String;
use parse::Parser;
use serde_json::{Map, Value};

/// `hashFiles(patterns...)`, as the runner answers it.
pub type HashFiles<'a> = &'a dyn Fn(&[String]) -> String;

/// Where an expression is evaluated: the contexts (`github`, `env`,
/// `matrix`, `steps`, ...) and the run so far, for the status functions.
#[derive(Clone, Copy, losos_fields::Fields)]
#[fields(get(contexts), with)]
pub struct Scope<'a> {
    contexts: &'a Map<String, Value>,
    /// Something before this failed (a step, or a job this one needs).
    failed: bool,
    /// The run was cancelled.
    cancelled: bool,
    /// `hashFiles(...)`: the runner hashes files in the workspace; where
    /// there is no workspace it is the empty string.
    hash_files: Option<HashFiles<'a>>,
}

impl<'a> Scope<'a> {
    /// A run in which nothing failed, was cancelled or can be hashed.
    #[must_use]
    pub fn new(contexts: &'a Map<String, Value>) -> Scope<'a> {
        Scope {
            contexts,
            failed: false,
            cancelled: false,
            hash_files: None,
        }
    }

    /// Evaluate one expression (without the `${{ }}`).
    ///
    /// # Errors
    /// What is wrong with the expression, or with a call in it.
    pub fn evaluate(&self, src: &str) -> Result<Value, String> {
        Parser::parse(src)?.eval(self)
    }
}
