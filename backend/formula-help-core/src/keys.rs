//! The keys of every description and every sentence about a mistake.

use alloc::{format, string::String, vec::Vec};

use crate::{sheet::Function, tex::Commands};

/// Their words are the web UI's, `src/i18n/code-help-formulas.ts`.
#[derive(Debug, Clone, Copy)]
pub enum Keys {}

impl Keys {
    #[must_use]
    pub fn all() -> Vec<String> {
        let mut keys = Commands::read().keys();
        keys.extend(Function::all().map(Function::about));
        let words = [
            "column", "cell", "range", "AND", "OR", "NOT", "TRUE", "FALSE",
        ];
        keys.extend(words.map(|word| format!("formulaHelp.sheet.{word}")));
        let flaws = [
            "start",
            "letter",
            "quote",
            "bracket",
            "function",
            "arguments",
            "column",
            "formulas",
            "row",
            "range",
            "place",
            "whole",
            "command",
            "long",
            "deep",
        ];
        keys.extend(flaws.map(|flaw| format!("formulaHelp.flaw.{flaw}")));
        keys.sort_unstable();
        keys.dedup();
        keys
    }
}
