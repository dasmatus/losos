//! What the builder writes, and what the model is told before each.

use alloc::string::String;
use alloc::vec::Vec;

use losos_widget::ENTRY_FILE;
use serde::Serialize;
use serde_json::{json, Value};

use crate::writing::Writing;

/// What the builder writes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    /// A tile for the board (`losos_widget`).
    Widget,
    /// An app with a page of its own (`crate::user_apps` in lososd).
    App,
}

impl Kind {
    /// The word for it in a sentence.
    #[must_use]
    pub fn noun(self) -> &'static str {
        match self {
            Kind::Widget => "widget",
            Kind::App => "app",
        }
    }

    /// What the model is told before writing one, as chat turns. A small
    /// model copies the shape of an answer it has seen itself give far more
    /// reliably than one described in the system turn. About 2,300 tokens.
    #[must_use]
    pub fn prompt(self) -> &'static str {
        match self {
            Kind::Widget => include_str!("widget-prompt.md"),
            Kind::App => include_str!("app-prompt.md"),
        }
    }

    /// The answer's shape, as the model is reminded of it.
    pub(crate) fn shape(self) -> &'static str {
        match self {
            Kind::Widget => "one ```html code block, then the Summary: line",
            Kind::App => "one ```jsx code block, then the Name: and Summary: lines",
        }
    }

    /// The file a bare source is: the widget's entry, or the app's own.
    #[must_use]
    pub fn source_file(self) -> &'static str {
        match self {
            Kind::Widget => ENTRY_FILE,
            Kind::App => "app.jsx",
        }
    }

    /// How many times it goes back to the model after the first answer. Each
    /// is a full answer, a minute or two on a small box; a widget gets one,
    /// because it cannot be tried, only checked.
    #[must_use]
    pub fn fixes(self) -> usize {
        match self {
            Kind::Widget => 1,
            Kind::App => 3,
        }
    }

    /// The prompt as chat messages: the text after each `<!-- role -->`
    /// marker is one turn. The system turn carries the rule on wording.
    #[must_use]
    pub fn messages(self) -> Vec<Value> {
        let mut messages: Vec<Value> = Vec::new();
        let mut role: Option<&str> = None;
        let mut text = String::new();
        let mut flush = |role: Option<&str>, text: &mut String| {
            if let Some(role) = role {
                let said = text.trim_end_matches('\n');
                let content = if role == "system" {
                    Writing::with(said)
                } else {
                    String::from(said)
                };
                messages.push(json!({ "role": role, "content": content }));
            }
            text.clear();
        };
        for line in self.prompt().split_inclusive('\n') {
            let marker = line
                .trim()
                .strip_prefix("<!-- ")
                .and_then(|rest| rest.strip_suffix(" -->"))
                .filter(|name| matches!(*name, "system" | "user" | "assistant"));
            if let Some(next) = marker {
                flush(role, &mut text);
                role = Some(next);
            } else {
                text.push_str(line);
            }
        }
        flush(role, &mut text);
        messages
    }
}
