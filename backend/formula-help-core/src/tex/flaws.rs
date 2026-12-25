//! What is wrong with a `TeX` formula, as the parser a paper is drawn with
//! finds it: it stops at the first mistake.

use alloc::{
    string::{String, ToString},
    vec,
    vec::Vec,
};
use core::ops::Range;

use losos_editor_core::{Flaw, Language};
use losos_mdx::{Equation, Limit};
use math_core::{LatexError, LatexToMathML, MathCoreConfig, MathDisplay};

use super::Tex;

impl Tex {
    /// The first mistake. With `known`, a command the parser does not know
    /// is one.
    fn mistake(&self, known: bool) -> Option<LatexError> {
        let config = MathCoreConfig {
            ignore_unknown_commands: !known,
            ..MathCoreConfig::default()
        };
        let parser = LatexToMathML::new(config, Vec::new()).ok()?;
        let drawn = parser.convert_with_local_state(&self.text, MathDisplay::Block);
        drawn.err().map(|error| *error)
    }

    /// The stretch to mark: what the parser names, or the last sign when it
    /// missed something at the end.
    fn marked(&self, bytes: &Range<usize>) -> Range<usize> {
        let end = self.text.trim_end().len();
        if bytes.start < end && bytes.start < bytes.end {
            return self.place().range(bytes.start, bytes.end);
        }
        let last = self.text[..end].char_indices().next_back();
        self.place().range(last.map_or(0, |(byte, _)| byte), end)
    }

    pub(super) fn found(&self) -> Vec<Flaw> {
        let whole = || self.place().range(0, self.text.len());
        if self.text.trim().is_empty() {
            return Vec::new();
        }
        if self.text.len() > Limit::Tex.get() {
            return vec![Flaw::refused(whole(), "formulaHelp.flaw.long", Vec::new())];
        }
        if Equation::nesting(&self.text) > Limit::TexNesting.get() {
            return vec![Flaw::refused(whole(), "formulaHelp.flaw.deep", Vec::new())];
        }
        let mut flaws = Vec::new();
        let mut broken = self.mistake(true);
        // A paper draws a command it does not know as its own name.
        if let Some(name) = broken.as_ref().and_then(|error| self.unknown(error)) {
            let range = self.marked(&broken.as_ref().map_or(0..0, |error| error.0.clone()));
            let holes = vec![("name", name)];
            flaws.push(Flaw::warning(range, "formulaHelp.flaw.command", holes));
            broken = self.mistake(false);
        }
        flaws.extend(broken.map(|error| Flaw::error(self.marked(&error.0), &error.to_string())));
        flaws
    }

    /// The command an error says is unknown.
    fn unknown(&self, error: &LatexError) -> Option<String> {
        let named = error.to_string().starts_with("Unknown command");
        named.then(|| {
            self.text
                .get(error.0.clone())
                .unwrap_or_default()
                .to_string()
        })
    }
}
