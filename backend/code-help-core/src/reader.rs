//! Reads a script or markup into pieces, as far as it can be: a text being
//! written is broken most of the time.

mod brackets;
mod code;
mod markup;

use alloc::{vec, vec::Vec};
use core::ops::Range;

use crate::token::{Shape, Token, Zone};

/// What a text starts as.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Dialect {
    Script,
    /// A script with tags in it.
    Jsx,
    Html,
    Mdx,
}

/// What the next letter belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Mode {
    Code,
    Template,
    Tag { closing: bool },
    Prose,
}

#[derive(Debug)]
pub(crate) struct Reader<'a> {
    text: &'a str,
    dialect: Dialect,
    tokens: Vec<Token<'a>>,
    modes: Vec<Mode>,
    /// From which byte on a zone holds.
    zones: Vec<(usize, Zone)>,
    /// Comments, code samples and patterns.
    quiet: Vec<Range<usize>>,
    /// The scripts inside markup.
    scripts: Vec<Range<usize>>,
    styles: Vec<Range<usize>>,
    /// For each piece the bracket around it, and for a bracket its other half.
    around: Vec<Option<usize>>,
    halves: Vec<Option<usize>>,
}

impl<'a> Reader<'a> {
    pub(crate) fn new(text: &'a str, dialect: Dialect) -> Reader<'a> {
        let base = match dialect {
            Dialect::Script | Dialect::Jsx => Mode::Code,
            Dialect::Html | Dialect::Mdx => Mode::Prose,
        };
        let mut reader = Reader {
            text,
            dialect,
            tokens: Vec::new(),
            modes: vec![base],
            zones: Vec::new(),
            quiet: Vec::new(),
            scripts: Vec::new(),
            styles: Vec::new(),
            around: Vec::new(),
            halves: Vec::new(),
        };
        reader.mark_zone(0);
        let mut at = 0;
        while at < text.len() {
            // Every step goes on by at least one letter.
            at = match reader.mode() {
                Mode::Code => reader.code(at),
                Mode::Template => reader.template(at),
                Mode::Tag { closing } => reader.tag(at, closing),
                Mode::Prose => reader.prose(at),
            }
            .max(at + 1);
        }
        reader.match_brackets();
        reader
    }

    fn mode(&self) -> Mode {
        self.modes.last().copied().unwrap_or(Mode::Code)
    }

    fn enter(&mut self, mode: Mode, at: usize) {
        self.modes.push(mode);
        self.mark_zone(at);
    }

    /// Back to what is around; the outermost is never left.
    fn leave(&mut self, at: usize) {
        if self.modes.len() > 1 {
            self.modes.pop();
        }
        self.mark_zone(at);
    }

    fn mark_zone(&mut self, at: usize) {
        let zone = self.zone();
        self.zones.push((at, zone));
    }

    fn zone(&self) -> Zone {
        match self.mode() {
            Mode::Code => Zone::Code,
            Mode::Template => Zone::Template,
            Mode::Tag { .. } => Zone::Tag,
            Mode::Prose => Zone::Prose,
        }
    }

    fn rest(&self, at: usize) -> &'a str {
        self.text.get(at..).unwrap_or_default()
    }

    fn push(&mut self, shape: Shape, from: usize, to: usize) -> usize {
        let token = Token::build()
            .shape(shape)
            .zone(self.zone())
            .from(from)
            .to(to)
            .text(self.text.get(from..to).unwrap_or_default());
        self.tokens.push(token.done());
        to
    }

    pub(crate) fn tokens(&self) -> &[Token<'a>] {
        &self.tokens
    }

    pub(crate) fn token(&self, index: usize) -> Option<Token<'a>> {
        self.tokens.get(index).copied()
    }

    pub(crate) fn text(&self) -> &'a str {
        self.text
    }

    pub(crate) fn scripts(&self) -> &[Range<usize>] {
        &self.scripts
    }

    pub(crate) fn styles(&self) -> &[Range<usize>] {
        &self.styles
    }

    pub(crate) fn zone_at(&self, at: usize) -> Zone {
        let before = self.zones.iter().rev().find(|(from, _)| *from <= at);
        before.map_or(Zone::Code, |(_, zone)| *zone)
    }

    /// Whether a place is in a comment, a code sample or a pattern.
    pub(crate) fn quiet(&self, at: usize) -> bool {
        self.quiet
            .iter()
            .any(|quiet| quiet.start < at && at <= quiet.end)
    }

    /// How many pieces start before a place.
    pub(crate) fn before(&self, at: usize) -> usize {
        self.tokens.partition_point(|token| token.from() < at)
    }

    /// The piece a place is in or at the end of.
    pub(crate) fn touching(&self, at: usize) -> Option<usize> {
        let last = self.before(at).checked_sub(1)?;
        (at <= self.tokens.get(last)?.to()).then_some(last)
    }
}
