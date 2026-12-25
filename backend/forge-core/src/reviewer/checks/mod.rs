//! The box's own checks: a short list of bug shapes that show in one line
//! (or one React effect) and are almost never right.

// They exist because of what the box's default model can do. Measured on
// planted bugs, Qwen2.5-Coder 1.5B (the model a 4 GiB box runs) found none
// of them when asked to review freely, and answered "yes, a bug" for most
// lines when asked line by line; 7B found most of them with no false
// alarms. So the box points out what it can tell for certain, in its own
// words, and the model adds what it finds beside that. Every check here
// should stay quiet on code that is fine: one that cries wolf teaches
// people to skip the reviewer.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use super::patch::{FileKind, Kind, Line, Piece};

mod code;
mod effects;
mod equality;
mod python;
mod rust_range;
mod safety_step;
mod secret;
mod shell;
mod shell_words;
mod sql;

use code::Code;
use effects::Effects;
use equality::Equality;
use python::Python;
use rust_range::RustRange;
use safety_step::SafetyStep;
use secret::Secret;
use shell::Shell;
use shell_words::ShellWords;
use sql::Sql;

/// One line a check flagged, with what to tell the author.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(line))]
pub(crate) struct Lead {
    line: u32,
    /// Which check, for the logs and the tests.
    check: &'static str,
    /// The comment, written for the author.
    message: String,
    /// The line as it should read, when the fix is that one line.
    suggestion: Option<String>,
}

impl Lead {
    fn new(line: u32, check: &'static str, message: impl Into<String>) -> Lead {
        Lead {
            line,
            check,
            message: message.into(),
            suggestion: None,
        }
    }

    /// The comment for the author.
    pub(crate) fn body(&self) -> String {
        match &self.suggestion {
            Some(fixed) => format!("{}\n\n```suggestion\n{fixed}\n```", self.message),
            None => self.message.clone(),
        }
    }
}

/// The box's checks, run over a piece.
pub(crate) struct Checks;

impl Checks {
    /// Every check that applies to the file's language, on the piece's added
    /// lines. At most one lead per line: the first check that matches. `head`
    /// is the whole file as the pull request leaves it, when the caller has
    /// it: a React effect's opening line is often outside the diff's context.
    pub(crate) fn leads(path: &str, piece: &Piece, head: Option<&str>) -> Vec<Lead> {
        let lang = FileKind::language(path);
        let mut out: Vec<Lead> = Vec::new();
        let mut push = |lead: Lead| {
            if !out.iter().any(|l| l.line == lead.line) {
                out.push(lead);
            }
        };
        let added: Vec<&Line> = piece
            .lines()
            .iter()
            .filter(|l| l.kind() == Kind::Added && l.number().is_some())
            .collect();
        for line in &added {
            let number = line.number().unwrap_or(0);
            let text = line.text().as_str();
            if let Some(lead) = Secret::check(number, text) {
                push(lead);
                continue;
            }
            if let Some(lead) = Sql::check(number, text, lang) {
                push(lead);
                continue;
            }
            match lang {
                "Shell" | "Dockerfile" | "Makefile" => {
                    if let Some(lead) = Shell::check(number, text) {
                        push(lead);
                    }
                }
                "Python" => {
                    if let Some(lead) = Python::mutable_default(number, text) {
                        push(lead);
                    } else if let Some(lead) = Python::shell_command(number, text) {
                        push(lead);
                    }
                }
                "Rust" => {
                    if let Some(lead) = RustRange::check(number, text) {
                        push(lead);
                    }
                }
                "TypeScript" | "TypeScript (React)" | "JavaScript" | "JavaScript (React)" => {
                    if let Some(lead) = Equality::check(number, text) {
                        push(lead);
                    }
                }
                _ => {}
            }
        }
        if lang.contains("React")
            || lang.starts_with("TypeScript")
            || lang.starts_with("JavaScript")
        {
            for lead in Effects::check(piece, head) {
                push(lead);
            }
        }
        for lead in SafetyStep::check(piece) {
            push(lead);
        }
        out.sort_by_key(|l| l.line);
        out
    }
}

#[cfg(test)]
mod tests;
