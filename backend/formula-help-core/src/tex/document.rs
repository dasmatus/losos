//! A whole `TeX` document, helped with inside its formulas only.

use alloc::{string::String, vec::Vec};
use core::ops::Range;

use losos_editor_core::{Call, Flaw, Hover, Language, Offers, Place};

use super::{spot::Spot, Tex};

/// A `.tex` file. Its mistakes are left to the program that sets it, which
/// knows the packages and commands the file brings.
#[derive(Debug, Clone, losos_fields::Fields)]
#[fields(new, get)]
pub struct TexFile {
    text: String,
}

impl TexFile {
    /// What a formula that starts here ends with, and the length of its
    /// start.
    fn opened(rest: &str) -> Option<(String, usize)> {
        let pairs = [("$$", "$$"), ("$", "$"), ("\\[", "\\]"), ("\\(", "\\)")];
        let pair = pairs.iter().find(|(start, _)| rest.starts_with(start));
        if let Some((start, end)) = pair {
            return Some(((*end).into(), start.len()));
        }
        let name = rest.strip_prefix("\\begin{")?.split('}').next()?;
        let displays = ["equation", "align", "gather", "multline"];
        let display = displays.contains(&name.trim_end_matches('*'));
        display.then(|| {
            (
                alloc::format!("\\end{{{name}}}"),
                "\\begin{}".len() + name.len(),
            )
        })
    }

    /// The insides of the formulas, as bytes. One that is not closed goes
    /// on to the next empty line.
    pub(crate) fn formulas(&self) -> Vec<Range<usize>> {
        let mut formulas = Vec::new();
        let mut at = 0;
        while let Some(found) = self.text[at..].find(['$', '\\', '%']) {
            at += found;
            let rest = &self.text[at..];
            if let Some((end, start)) = TexFile::opened(rest) {
                let inside = &rest[start..];
                let paragraph = inside.find("\n\n").unwrap_or(inside.len());
                let length = inside[..paragraph].find(&end);
                let from = at + start;
                let to = from + length.unwrap_or(paragraph);
                formulas.push(from..to);
                at = to + length.map_or(0, |_| end.len());
            } else if rest.starts_with('%') {
                at += rest.find('\n').unwrap_or(rest.len());
            } else {
                at += Spot::commands(rest)
                    .first()
                    .map_or(1, |command| command.end);
            }
        }
        formulas
    }

    /// The formula around an offset, and the offset it starts at.
    fn around(&self, at: usize) -> Option<(Tex, usize)> {
        let byte = self.place().byte(at);
        let holds = |part: &Range<usize>| part.start <= byte && byte <= part.end;
        let part = self.formulas().into_iter().find(holds)?;
        let start = self.place().units(part.start);
        Some((Tex::new(self.text[part].into()), start))
    }
}

impl Language for TexFile {
    fn place(&self) -> Place<'_> {
        Place::new(&self.text)
    }

    fn fence(&self) -> &'static str {
        "latex"
    }

    fn offers(&self, at: usize) -> Option<Offers> {
        let (formula, start) = self.around(at)?;
        let found = formula.offers(at - start)?;
        let range = found.range().start + start..found.range().end + start;
        Some(Offers::new(range, found.offers().clone()))
    }

    fn hover(&self, at: usize) -> Option<Hover> {
        let (formula, start) = self.around(at)?;
        let found = formula.hover(at - start)?;
        let range = found.range().start + start..found.range().end + start;
        Some(Hover::new(
            range,
            found.shape().clone(),
            found.about().clone(),
        ))
    }

    fn call(&self, _at: usize) -> Option<Call> {
        None
    }

    fn flaws(&self) -> Vec<Flaw> {
        Vec::new()
    }
}
