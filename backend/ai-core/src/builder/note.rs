//! What the model is told when its answer needs another turn.

use alloc::format;
use alloc::string::{String, ToString};
use core::fmt::Write as _;

use super::Kind;

impl Kind {
    /// What the model is told when its answer repeated itself.
    pub(crate) fn loop_note(self) -> String {
        let noun = self.noun();
        let repeat = match self {
            Kind::Widget => "make repeated elements in the script with a for loop",
            Kind::App => "make repeated elements with .map over an array",
        };
        format!(
            "Your answer repeated the same line over and over and was cut off. Write the whole {noun} again, short: {repeat}, never one line per element. Same shape: {}.",
            self.shape()
        )
    }

    /// What the model is told when mistakes were found in its answer.
    pub(crate) fn repair_note(self, problems: &[String], request: &str) -> String {
        let noun = self.noun();
        let mut note = format!("Your {noun} has these mistakes:\n");
        for problem in problems {
            note.push_str("- ");
            note.push_str(problem);
            note.push('\n');
        }
        // The request again, last: a small model asked for a fix three turns
        // in drifts towards the examples it was shown first.
        let _ = write!(
            note,
            "Send the whole {noun} again with them fixed, in the same shape: {}. It is still the {noun} for: {}",
            self.shape(),
            request.trim()
        );
        note
    }

    /// The finding on an answer that has no app in it.
    pub(crate) fn no_app_note() -> String {
        "The answer has no ```jsx code block with the app in it.".to_string()
    }

    /// The finding on an answer that is the instructions' example for
    /// `example`.
    pub(crate) fn example_note(self, example: &str) -> String {
        let noun = self.noun();
        format!(
            "This is the example from the instructions, the {noun} for \"{example}\", not the {noun} that was asked for. Write the {noun} for what was asked."
        )
    }
}
