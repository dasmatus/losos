//! A note or a wiki page, where only links between pages and tags get help.

use alloc::{
    collections::BTreeSet,
    format,
    string::{String, ToString},
    vec::Vec,
};

use losos_cloud_core::notes::scan::Scanned;
use losos_editor_core::{Call, Flaw, Hover, Language, Offer, Offers, Place, Sort};

use crate::markdown::Markdown;

mod names;
mod page;
mod spot;

use names::Names;
pub use page::Page;
pub(crate) use spot::Spot;

/// What stands beside the page being written.
pub trait Vault {
    fn pages(&self) -> Vec<Page>;

    /// The files that are no pages, by their paths.
    fn files(&self) -> Vec<String>;

    /// The tags in use, without the `#`.
    fn tags(&self) -> Vec<String>;

    /// The text of the page a link names, for its headings.
    fn text(&self, target: &str) -> Option<String>;
}

#[derive(Debug, losos_fields::Fields)]
#[fields(get(text))]
pub struct Note<V> {
    text: String,
    /// The folder of a wiki page, whose links start there; a note has none.
    wiki: Option<String>,
    vault: V,
}

impl<V: Vault> Note<V> {
    /// A note, whose links name other notes as Obsidian does.
    #[must_use]
    pub fn new(text: String, vault: V) -> Note<V> {
        let wiki = None;
        Note { text, wiki, vault }
    }

    /// A page of a wiki, in `folder`.
    #[must_use]
    pub fn wiki(text: String, folder: String, vault: V) -> Note<V> {
        let wiki = Some(folder);
        Note { text, wiki, vault }
    }

    pub(crate) fn spot(&self, units: usize) -> Option<Spot> {
        let at = self.place().byte(units);
        let spot = Spot::at(&self.text, at)?;
        // A wiki's address has no place for a heading.
        let heading = matches!(spot, Spot::Heading { .. });
        (!heading || self.wiki.is_none()).then_some(spot)
    }

    /// A suggestion that writes `text`, and the brackets after it where they
    /// are missing.
    fn link(&self, at: usize, sort: Sort, says: &str, shape: &str, text: &str) -> Offer {
        let closed = self.text[at..].starts_with("]]");
        let text = format!("{text}{}", if closed { "" } else { "]]" });
        Offer::build()
            .name(says.to_string())
            .sort(sort)
            .shape(shape.to_string())
            .snippet(Offer::literal(&text))
            .about(None)
            .done()
    }

    fn links(&self, at: usize) -> Vec<Offer> {
        let pages = self.vault.pages();
        if let Some(folder) = &self.wiki {
            let pages = pages.iter().map(Page::path);
            let shown = pages.filter(|name| !Names::file(name).starts_with('_'));
            return shown
                .map(|name| {
                    let text = Names::wiki(name, folder);
                    self.link(at, Sort::Page, &Names::title(name), name, &text)
                })
                .collect();
        }
        let files = self.vault.files();
        let names = Names::new(&pages, &files);
        let mut offers = Vec::new();
        for page in pages.iter().filter(|page| Names::can_link(page.path())) {
            let name = names.page(page.path());
            offers.push(self.link(at, Sort::Page, &name, page.path(), &name));
            for alias in page.aliases().iter().filter(|alias| Names::can_link(alias)) {
                let text = format!("{name}|{alias}");
                offers.push(self.link(at, Sort::Page, alias, page.path(), &text));
            }
        }
        for file in files.iter().filter(|file| Names::can_link(file)) {
            let name = names.attachment(file);
            offers.push(self.link(at, Sort::File, &name, file, &name));
        }
        offers
    }

    fn headings(&self, at: usize, target: &str) -> Option<Vec<Offer>> {
        let text = if target.is_empty() {
            self.text.clone()
        } else {
            self.vault.text(target)?
        };
        let mut seen = BTreeSet::new();
        let headings = Markdown::headings(&text).into_iter();
        let offers = headings.filter_map(|heading| {
            let name = Names::heading(&heading);
            let fresh = !name.is_empty() && seen.insert(name.clone());
            fresh.then(|| self.link(at, Sort::Heading, &name, &heading, &name))
        });
        Some(offers.collect())
    }

    /// The tags of the vault, then those of this text that are new. The one
    /// being written is not one of them.
    fn tags(&self, from: usize) -> Vec<Offer> {
        let rest = &self.text[from..];
        let written = rest.trim_start_matches(Spot::in_tag);
        let mut text = String::from(&self.text[..from]);
        text.push(' ');
        text.push_str(written);
        let own = Scanned::note(&text, |_| None);
        let mut seen = BTreeSet::new();
        let all = self.vault.tags().into_iter().chain(own.tags().clone());
        all.filter(|tag| seen.insert(tag.to_lowercase()))
            .map(|tag| {
                let shape = format!("#{tag}");
                Offer::build()
                    .name(tag.clone())
                    .sort(Sort::Tag)
                    .shape(shape)
                    .snippet(tag)
                    .about(None)
                    .done()
            })
            .collect()
    }
}

impl<V: Vault> Language for Note<V> {
    fn place(&self) -> Place<'_> {
        Place::new(&self.text)
    }

    fn fence(&self) -> &'static str {
        "markdown"
    }

    fn offers(&self, units: usize) -> Option<Offers> {
        let at = self.place().byte(units);
        let spot = self.spot(units)?;
        let offers = match &spot {
            Spot::Link { .. } => self.links(at),
            Spot::Heading { target, .. } => self.headings(at, target)?,
            Spot::Tag { from, .. } => self.tags(*from),
        };
        let range = self.place().range(spot.from(), at);
        (!offers.is_empty()).then(|| Offers::new(range, offers))
    }

    fn hover(&self, _at: usize) -> Option<Hover> {
        None
    }

    fn call(&self, _at: usize) -> Option<Call> {
        None
    }

    /// None: a link to a page nobody wrote yet is how one begins.
    fn flaws(&self) -> Vec<Flaw> {
        Vec::new()
    }
}
