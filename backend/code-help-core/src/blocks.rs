//! A Markdown file, where only the code blocks get help.

use alloc::{
    boxed::Box,
    string::{String, ToString},
    vec::Vec,
};
use core::ops::Range;

use losos_editor_core::{Call, Flaw, Hover, Language, Offer, Offers, Place, Sort};

use crate::markdown::{Block, Markdown};
use crate::{Draft, Format};

/// The languages a code block can be in.
pub trait Samples {
    /// The names offered after the fence.
    fn names(&self) -> Vec<&'static str>;

    /// The code under a name, or nothing where the language is not known.
    fn read(&self, name: &str, code: String) -> Option<Box<dyn Language>>;
}

/// What a widget and a mini-app are written in.
#[derive(Debug, Clone, Copy)]
pub struct BoxCode;

impl BoxCode {
    /// The format a block's name stands for.
    #[must_use]
    pub fn format(name: &str) -> Option<Format> {
        match name {
            "js" | "mjs" => Some(Format::JavaScript),
            // A page is a file with a name, which a block has not.
            _ if name.starts_with("mdx:") => None,
            _ => Format::named(name),
        }
    }
}

impl Samples for BoxCode {
    fn names(&self) -> Vec<&'static str> {
        ["css", "html", "js", "jsx"].into()
    }

    fn read(&self, name: &str, code: String) -> Option<Box<dyn Language>> {
        let draft = Draft::new(BoxCode::format(name)?, code, Vec::new());
        Some(Box::new(draft))
    }
}

#[derive(Debug, losos_fields::Fields)]
#[fields(get(text))]
pub struct Blocks<S> {
    text: String,
    markdown: Markdown,
    samples: S,
}

impl<S: Samples> Blocks<S> {
    #[must_use]
    pub fn new(text: String, samples: S) -> Blocks<S> {
        Blocks {
            markdown: Markdown::of(&text),
            text,
            samples,
        }
    }

    /// The block whose code a place is in. A quoted one has a `>` on every
    /// line, so its code cannot be read.
    fn around(&self, units: usize) -> Option<&Block> {
        let at = self.place().byte(units);
        let mut blocks = self.markdown.blocks().iter();
        blocks.find(|block| {
            let code = block.code();
            // The last line of a text can be the one that names the language.
            let after = block.name().end < at && code.start <= at;
            !block.quoted() && after && (at < code.end || !block.closed())
        })
    }

    /// The language of the block a place is in, and where its code is.
    #[must_use]
    pub fn code(&self, at: usize) -> Option<(String, Range<usize>)> {
        let block = self.around(at)?;
        let code = self.place().range(block.code().start, block.code().end);
        Some((block.language().clone(), code))
    }

    /// The code around a place as a text of its own, and where it starts.
    fn sample(&self, at: usize) -> Option<(Box<dyn Language>, usize)> {
        let block = self.around(at)?;
        let code = self.text[block.code().clone()].to_string();
        let sample = self.samples.read(block.language(), code)?;
        Some((sample, self.place().units(block.code().start)))
    }

    /// The languages to choose from, where a block names its own.
    fn languages(&self, units: usize) -> Option<Offers> {
        let at = self.place().byte(units);
        let mut blocks = self.markdown.blocks().iter();
        let block = blocks.find(|block| block.name().start <= at && at <= block.name().end)?;
        let names = self.samples.names().into_iter();
        let offers = names.map(|name| Offer::plain(name, Sort::Value)).collect();
        let range = self.place().range(block.name().start, at);
        Some(Offers::new(range, offers))
    }
}

impl<S: Samples> Language for Blocks<S> {
    fn place(&self) -> Place<'_> {
        Place::new(&self.text)
    }

    fn fence(&self) -> &'static str {
        "markdown"
    }

    fn offers(&self, at: usize) -> Option<Offers> {
        if let Some((sample, from)) = self.sample(at) {
            return Some(sample.offers(at - from)?.moved(from));
        }
        self.languages(at)
    }

    fn hover(&self, at: usize) -> Option<Hover> {
        let (sample, from) = self.sample(at)?;
        Some(sample.hover(at - from)?.moved(from))
    }

    fn call(&self, at: usize) -> Option<Call> {
        let (sample, from) = self.sample(at)?;
        Some(sample.call(at - from)?.moved(from))
    }

    /// None: code in a document is often a part of something longer.
    fn flaws(&self) -> Vec<Flaw> {
        Vec::new()
    }
}
