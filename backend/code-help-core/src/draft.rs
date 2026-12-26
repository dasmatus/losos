//! One file being written.

use alloc::{string::String, vec::Vec};

use losos_editor_core::{Call, Flaw, Hover, Language, Offers, Place, Sort};
use losos_script_check_core::{AppCheck, Found, Syntax};

use crate::answer::Within;
use crate::api::Frame;
use crate::format::Format;
use crate::page::PageHelp;
use crate::reader::{Dialect, Reader};
use crate::script::ScriptHelp;
use crate::style::Style;
use crate::token::{Shape, Token};

/// A file, and the names of the files beside it.
#[derive(Debug, Clone, losos_fields::Fields)]
#[fields(new, get(text))]
pub struct Draft {
    format: Format,
    text: String,
    files: Vec<String>,
}

/// The part of a file a place is in.
enum Part<'a> {
    Script(ScriptHelp<'a>, usize),
    Style(Style<'a>, usize),
    Page(PageHelp<'a>, usize),
    /// The tags of an HTML file.
    Tags(usize),
}

impl Draft {
    /// The part at an offset, with the byte of it the offset is.
    fn part(&self, units: usize) -> Part<'_> {
        let at = self.place().byte(units);
        let whole = Within::new(self.place(), 0);
        match &self.format {
            Format::JavaScript => Part::Script(self.script(&self.text, Frame::Widget, 0), at),
            Format::Jsx => Part::Script(self.script(&self.text, Frame::App, 0), at),
            Format::Css => Part::Style(Style::new(&self.text, whole, &self.files), at),
            Format::Mdx(id) => Part::Page(PageHelp::new(&self.text, id, whole), at),
            Format::Html => {
                let reader = Reader::new(&self.text, Dialect::Html);
                let holds = |part: &&core::ops::Range<usize>| part.start <= at && at <= part.end;
                if let Some(part) = reader.scripts().iter().find(holds) {
                    let text = &self.text[part.clone()];
                    return Part::Script(
                        self.script(text, Frame::Widget, part.start),
                        at - part.start,
                    );
                }
                if let Some(part) = reader.styles().iter().find(holds) {
                    let within = Within::new(self.place(), part.start);
                    let style = Style::new(&self.text[part.clone()], within, &self.files);
                    return Part::Style(style, at - part.start);
                }
                Part::Tags(at)
            }
        }
    }

    fn script<'a>(&'a self, text: &'a str, frame: Frame, base: usize) -> ScriptHelp<'a> {
        ScriptHelp::new(text, frame, Within::new(self.place(), base), &self.files)
    }

    /// The widget's files in a `src` or `href`.
    fn linked(&self, at: usize) -> Option<Offers> {
        let reader = Reader::new(&self.text, Dialect::Html);
        let index = reader.touching(at)?;
        let token = reader.token(index)?;
        let inside = matches!(token.shape(), Shape::Text { closed } if at < token.to() || !closed);
        let named = index.checked_sub(2).and_then(|name| reader.token(name));
        let names_file = |name: Token<'_>| matches!(name.text(), "src" | "href");
        if !inside || !named.is_some_and(names_file) {
            return None;
        }
        let files = self.files.iter().filter(|file| *file != "index.html");
        let files: Vec<String> = files.cloned().collect();
        let offers = Within::texts(&files, Sort::File, |_| None);
        Within::new(self.place(), 0).offers(token.from() + 1, at, offers)
    }

    /// What a check found, from a byte of the file on.
    fn errors(&self, found: &[Found], base: usize) -> Vec<Flaw> {
        let within = Within::new(self.place(), base);
        let errors = found
            .iter()
            .map(|found| Flaw::error(within.range(found.range()), found.bare()));
        errors.collect()
    }

    fn script_flaws(&self, text: &str, base: usize) -> Vec<Flaw> {
        let broken = Syntax::Script.check(text);
        if !broken.is_empty() {
            return self.errors(&broken, base);
        }
        self.script(text, Frame::Widget, base).flaws()
    }
}

impl Language for Draft {
    fn place(&self) -> Place<'_> {
        Place::new(&self.text)
    }

    fn fence(&self) -> &'static str {
        match self.format {
            Format::Html => "html",
            Format::Css => "css",
            Format::JavaScript => "javascript",
            Format::Jsx => "jsx",
            Format::Mdx(_) => "mdx",
        }
    }

    fn offers(&self, at: usize) -> Option<Offers> {
        match self.part(at) {
            Part::Script(script, at) => script.offers(at),
            Part::Style(style, at) => style.offers(at),
            Part::Page(page, at) => page.offers(at),
            Part::Tags(at) => self.linked(at),
        }
    }

    fn hover(&self, at: usize) -> Option<Hover> {
        match self.part(at) {
            Part::Script(script, at) => script.hover(at),
            Part::Style(style, at) => style.hover(at),
            Part::Page(page, at) => page.hover(at),
            Part::Tags(_) => None,
        }
    }

    fn call(&self, at: usize) -> Option<Call> {
        match self.part(at) {
            Part::Script(script, at) => script.call(at),
            _ => None,
        }
    }

    /// A page's are not here: `losos-mdx` finds them where it draws one.
    fn flaws(&self) -> Vec<Flaw> {
        match &self.format {
            _ if self.text.trim().is_empty() => Vec::new(),
            Format::Css | Format::Mdx(_) => Vec::new(),
            Format::JavaScript => self.script_flaws(&self.text, 0),
            Format::Jsx => {
                let check = AppCheck::of(&self.text);
                let mut flaws = self.errors(check.found(), 0);
                if check.script().is_some() {
                    // What the check of a whole app has said is not said twice.
                    let mut more = self.script(&self.text, Frame::App, 0).flaws();
                    more.retain(|one| flaws.iter().all(|flaw| flaw.range() != one.range()));
                    flaws.extend(more);
                }
                flaws
            }
            Format::Html => {
                let reader = Reader::new(&self.text, Dialect::Html);
                let scripts = reader.scripts().iter();
                scripts
                    .flat_map(|part| self.script_flaws(&self.text[part.clone()], part.start))
                    .collect()
            }
        }
    }
}
