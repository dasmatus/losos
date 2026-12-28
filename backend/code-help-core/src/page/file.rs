//! A page as a whole file: help while it is written, and what drawing it
//! finds. The admin pages draw a page themselves, so only `losos lsp` uses
//! this, and the pages' WebAssembly goes without the renderer.

use alloc::{
    string::{String, ToString},
    vec,
    vec::Vec,
};

use losos_editor_core::{Call, Flaw, Hover, Language, Offers, Place};
use losos_mdx::page::PageSpec;
use losos_mdx::Error;

use super::PageHelp;
use crate::{Draft, Format};

#[derive(Debug, Clone)]
pub struct PageFile {
    draft: Draft,
    page: Option<PageSpec>,
}

impl PageFile {
    /// `id` is the page's name, as `overview` or `settings.storage`.
    #[must_use]
    pub fn new(id: &str, text: String) -> PageFile {
        PageFile {
            draft: Draft::new(Format::Mdx(id.to_string()), text, Vec::new()),
            page: PageHelp::spec(id),
        }
    }

    /// From a line and a column, both from 1, to the end of what is there.
    /// Something left open is only missed at the end of the page, where
    /// there is nothing to underline: the last line is marked instead.
    fn mark(&self, line: usize, column: usize, says: &str) -> Flaw {
        let place = self.draft.place();
        let text = self.draft.text();
        let written = text.trim_end();
        let last = written.rfind('\n').map_or(0, |newline| newline + 1);
        let from = place.letter(line, column);
        let from = if from < written.len() { from } else { last };
        let rest = written.get(from..).unwrap_or_default();
        let ends = |letter: char| matches!(letter, '>' | '\n');
        let long = rest.find(ends).unwrap_or(rest.len());
        let tag = usize::from(rest[long..].starts_with('>'));
        Flaw::error(place.range(from, from + long + tag), says)
    }
}

impl Language for PageFile {
    fn place(&self) -> Place<'_> {
        self.draft.place()
    }

    fn fence(&self) -> &'static str {
        self.draft.fence()
    }

    fn offers(&self, at: usize) -> Option<Offers> {
        self.draft.offers(at)
    }

    fn hover(&self, at: usize) -> Option<Hover> {
        self.draft.hover(at)
    }

    fn call(&self, at: usize) -> Option<Call> {
        self.draft.call(at)
    }

    /// Nothing for a page this version does not know.
    fn flaws(&self) -> Vec<Flaw> {
        let Some(page) = &self.page else {
            return Vec::new();
        };
        match page.render(self.draft.text()) {
            Ok(drawn) => {
                let problems = drawn.problems.iter();
                problems
                    .map(|one| self.mark(one.place.line, one.place.column, &one.message))
                    .collect()
            }
            Err(Error::Syntax { place, message }) => {
                vec![self.mark(place.line, place.column, &message)]
            }
            Err(error) => vec![self.mark(1, 1, &error.to_string())],
        }
    }
}
