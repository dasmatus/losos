//! What the box's code model is asked about one issue, and how its answer
//! is read.

use crate::access::Refusal;
use crate::tracker::records::{Comment, Ticket};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::Write as _;
use serde::Deserialize;
use serde_json::{json, Value};

#[derive(Debug, Clone, Deserialize)]
pub struct AiAsk {
    /// `breakdown`: sub-issues for it; `summary`: what was said, short.
    task: String,
}

/// One question for the model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prompt {
    /// What the model is told it is and how it is to answer.
    system: &'static str,
    user: String,
    /// The longest answer, in tokens.
    max_tokens: u32,
}

impl Prompt {
    #[must_use]
    pub fn system(&self) -> &'static str {
        self.system
    }

    #[must_use]
    pub fn user(&self) -> &str {
        &self.user
    }

    #[must_use]
    pub fn max_tokens(&self) -> u32 {
        self.max_tokens
    }
}

impl AiAsk {
    /// The question about `ticket`, whose discussion is `comments`.
    ///
    /// # Errors
    /// When the task is neither of the two.
    pub fn prompt(&self, ticket: &Ticket, comments: &[Comment]) -> Result<Prompt, Refusal> {
        match self.task.as_str() {
            "breakdown" => Ok(Self::breakdown(ticket)),
            "summary" => Ok(Self::summary(ticket, comments)),
            other => Err(Refusal::bad(format!(
                "\"{other}\" is not breakdown or summary."
            ))),
        }
    }

    fn breakdown(ticket: &Ticket) -> Prompt {
        Prompt {
            system: "You split one task into smaller steps someone can do one at a time. \
             Answer with three to six steps, one per line, each line starting with \"- \". \
             Each step is a short imperative sentence. Write nothing else.",
            user: format!(
                "Task: {}\n\n{}",
                ticket.title(),
                Self::trim_to(ticket.body(), 3000)
            ),
            max_tokens: 200,
        }
    }

    /// The issue and its last twenty comments, oldest first.
    fn summary(ticket: &Ticket, comments: &[Comment]) -> Prompt {
        let mut user = format!(
            "Issue: {}\n\n{}\n",
            ticket.title(),
            Self::trim_to(ticket.body(), 2000)
        );
        for comment in comments.iter().rev().take(20).rev() {
            let _ = write!(
                user,
                "\n{}: {}\n",
                comment.author(),
                Self::trim_to(comment.body(), 600)
            );
        }
        Prompt {
            system: "You summarise an issue and its discussion for someone who has not read it. \
                 Answer in at most three short sentences: what the problem is, what was decided, \
                 what is left to do. Write nothing else.",
            user,
            max_tokens: 160,
        }
    }

    fn trim_to(text: &str, max: usize) -> String {
        text.chars().take(max).collect()
    }

    /// The model's `reply` as the page reads it: the text, and its steps
    /// when a breakdown was asked for.
    #[must_use]
    pub fn answer(&self, reply: &str) -> Value {
        let items = if self.task == "breakdown" {
            Self::steps(reply)
        } else {
            Vec::new()
        };
        json!({ "text": reply.trim(), "items": items })
    }

    /// The steps of a model's list: `- x`, `* x`, `1. x`, at most eight.
    fn steps(text: &str) -> Vec<String> {
        text.lines().filter_map(Self::step).take(8).collect()
    }

    fn step(line: &str) -> Option<String> {
        let line = line.trim();
        let rest = line
            .strip_prefix("- ")
            .or_else(|| line.strip_prefix("* "))
            .or_else(|| {
                let digits = line.find(|c: char| !c.is_ascii_digit())?;
                (digits > 0).then(|| line[digits..].trim_start_matches(['.', ')']).trim_start())
            })?;
        let rest = rest.trim().trim_end_matches('.').trim();
        (!rest.is_empty()).then(|| rest.chars().take(120).collect())
    }
}

#[cfg(test)]
mod tests;
