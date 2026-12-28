//! What a check of an app says.

use alloc::{
    format,
    string::{String, ToString},
    vec,
    vec::Vec,
};
use serde::Serialize;

use super::{Names, Problem};

/// A checked app: the script the frame runs, or the problems that stop it
/// from being made, and the problems that would stop it from running.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, losos_fields::Fields)]
#[fields(get, new)]
pub struct Checked {
    /// The compiled script, when the source parses.
    code: Option<String>,
    /// Each one a sentence, for the owner and for the model's second turn.
    problems: Vec<String>,
}

impl Checked {
    #[must_use]
    pub fn ok(&self) -> bool {
        self.code.is_some() && self.problems.is_empty()
    }

    /// A check that ended at one problem, with no script.
    #[must_use]
    pub fn stopped(problem: &Problem<'_>) -> Self {
        Checked {
            code: None,
            problems: vec![problem.to_string()],
        }
    }

    /// The script the frame runs: the compiled `body` in a block, after the
    /// names it was promised are bound, and `entry` mounted. Code that
    /// declares one of those names itself shadows it.
    #[must_use]
    pub fn mounted(body: &str, entry: &str) -> String {
        format!(
            "(function () {{\n\"use strict\";\nconst {{ {hooks} }} = window.React;\nconst {{ {components} }} = window.LosOS.ui;\nconst {{ {data} }} = window.LosOS;\n{{\n{body}\nwindow.LosOS.mount({entry});\n}}\n}})();\n",
            hooks = Names::Hooks.all().join(", "),
            components = Names::Components.all().join(", "),
            data = Names::Data.all().join(", "),
        )
    }
}
