//! Footnotes as Slovak typography sets them, "pod čiarou": numbered
//! through the document in reading order, each at the foot of the page
//! that cites it, under a short rule. Every citation is a note of its own,
//! so a source cited twice is a second note that repeats the first: a
//! note always stands on the page of its citation.

use crate::render::Writer;
use crate::{Parsed, Rendered, Resolver};
use markdown::mdast::{FootnoteDefinition, FootnoteReference, Node};

/// Where the notes are written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NotePlace {
    /// After the document, under a rule: a page on the screen has no foot.
    End,
    /// Where they are cited, as `span.footnote-text`, for a paged layout
    /// (the PDF) that moves each to the foot of its page.
    Foot,
}

/// The notes a document defines, and the one each citation names.
pub(crate) struct Notes<'a> {
    place: NotePlace,
    defined: Vec<&'a FootnoteDefinition>,
    /// Indexes into `defined`, one per citation, in reading order.
    calls: Vec<usize>,
    /// Writing a note's own text, where a citation is left as text.
    inside: bool,
}

impl<'a> Notes<'a> {
    pub(crate) fn new(place: NotePlace) -> Self {
        Notes {
            place,
            defined: Vec::new(),
            calls: Vec::new(),
            inside: false,
        }
    }

    /// Keeps the first definition of each label; a later one is ignored.
    pub(crate) fn define(&mut self, f: &'a FootnoteDefinition) {
        if !self.defined.iter().any(|d| d.identifier == f.identifier) {
            self.defined.push(f);
        }
    }
}

impl Writer<'_> {
    /// A citation: the next number, linked to its note at the end, or the
    /// note itself in place for a paged layout. One that names no note, or
    /// stands inside a note, is written as it was typed.
    pub(crate) fn footnote_call(&mut self, f: &FootnoteReference) {
        let found = self
            .notes
            .defined
            .iter()
            .position(|d| d.identifier == f.identifier);
        let Some(at) = found.filter(|_| !self.notes.inside) else {
            self.text(&format!(
                "[^{}]",
                f.label.as_deref().unwrap_or(&f.identifier)
            ));
            return;
        };
        self.notes.calls.push(at);
        let n = self.notes.calls.len();
        match self.notes.place {
            NotePlace::End => self.raw(&format!(
                "<sup class=\"footnote-ref\"><a href=\"#fn-{n}\" id=\"fnref-{n}\">{n}</a></sup>"
            )),
            NotePlace::Foot => {
                self.raw(&format!("<span class=\"footnote-text\" id=\"fn-{n}\">"));
                self.note_text(at, true);
                self.raw("</span>");
            }
        }
    }

    /// The notes after the document, under their rule, one per citation.
    pub(crate) fn footnote_section(&mut self) {
        if self.notes.calls.is_empty() || self.notes.place == NotePlace::Foot {
            return;
        }
        self.raw("<section class=\"footnotes\"><ol>");
        for (i, at) in self.notes.calls.clone().into_iter().enumerate() {
            let n = i + 1;
            self.raw(&format!("<li id=\"fn-{n}\">"));
            self.note_text(at, false);
            self.raw(&format!(
                " <a href=\"#fnref-{n}\" class=\"footnote-backref\">\u{21a9}</a></li>"
            ));
        }
        self.raw("</ol></section>");
    }

    /// The text of note `at`: its paragraphs, or in a line of their own
    /// (`inline`) their words with a space between.
    fn note_text(&mut self, at: usize, inline: bool) {
        let note = self.notes.defined[at];
        let (was_tight, was_inside) = (self.tight, self.notes.inside);
        self.tight = inline;
        self.notes.inside = true;
        for (i, c) in note.children.iter().enumerate() {
            if inline && i > 0 {
                self.raw(" ");
            }
            match c {
                Node::Paragraph(_) if inline => self.children(c),
                _ => self.node(c),
            }
        }
        self.tight = was_tight;
        self.notes.inside = was_inside;
    }
}

impl Parsed {
    /// Writes the document out for a paged layout: each note in place, as
    /// `span.footnote-text`, for the layout to move to its page's foot.
    pub fn render_paged(&self, resolver: &dyn Resolver) -> Rendered {
        self.finish(resolver, None, (crate::sanitize::clean, NotePlace::Foot))
    }
}
