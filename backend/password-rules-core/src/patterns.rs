//! Regular expressions in a script, each compiled once a run.

use alloc::{boxed::Box, collections::BTreeMap, format, string::String};

use regex::{Regex, RegexBuilder};
use rhai::{Array, EvalAltResult};

use crate::flaw::Note;
use crate::limits::Limit;

/// The patterns a run has used so far.
#[derive(Debug, Default)]
pub(crate) struct Patterns {
    known: BTreeMap<String, Regex>,
}

impl Patterns {
    /// Whether `pattern` matches somewhere in `text`.
    pub(crate) fn matches(
        &mut self,
        text: &str,
        pattern: &str,
    ) -> Result<bool, Box<EvalAltResult>> {
        Ok(self.compiled(pattern)?.is_match(text))
    }

    /// Every match of `pattern` in `text`, from left to right.
    pub(crate) fn find_all(
        &mut self,
        text: &str,
        pattern: &str,
    ) -> Result<Array, Box<EvalAltResult>> {
        let found = self.compiled(pattern)?.find_iter(text);
        Ok(found
            .take(Limit::Entries.size())
            .map(|one| one.as_str().into())
            .collect())
    }

    fn compiled(&mut self, pattern: &str) -> Result<&Regex, Box<EvalAltResult>> {
        if !self.known.contains_key(pattern) {
            if self.known.len() >= Limit::Patterns.size() {
                let most = Limit::Patterns.size();
                return Note::stop(format!("at most {most} patterns"));
            }
            self.known.insert(pattern.into(), Self::compile(pattern)?);
        }
        self.known
            .get(pattern)
            .map_or_else(|| Note::stop("that pattern is lost"), Ok)
    }

    fn compile(pattern: &str) -> Result<Regex, Box<EvalAltResult>> {
        if pattern.chars().count() > Limit::PatternChars.size() {
            let most = Limit::PatternChars.size();
            return Note::stop(format!("a pattern is at most {most} characters"));
        }
        // The reason would quote the pattern, which can hold the password.
        RegexBuilder::new(pattern)
            .size_limit(Limit::PatternBytes.size())
            .build()
            .or_else(|_| Note::stop("that pattern is not a regular expression"))
    }
}
