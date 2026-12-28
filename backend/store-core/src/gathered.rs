//! A list the Store's pages show, put together from the shelves the box
//! keeps. A source that has not answered is named in `unread`; the rest of
//! the list does not wait for it.

use alloc::{collections::BTreeSet, string::String, vec::Vec};

use crate::{
    CuratedMcp, CuratedService, CuratedSkill, Launch, LocalOnly, ServiceQuery, Shelf, Shown,
    StoreItem, StoreKind, StoreList, Taken,
};

/// A list being put together, one shelf at a time.
#[derive(Debug, Default)]
pub struct Gathered {
    items: Vec<StoreItem>,
    unread: Vec<String>,
    reading: bool,
    slow: bool,
}

impl Gathered {
    /// The shelves of the services catalogue.
    #[must_use]
    pub fn service_shelves() -> [Shelf; 12] {
        ServiceQuery::every().map(Shelf::Services)
    }

    /// The shelves of the skills catalogue: the default repositories and
    /// those in `added`, a comma or space separated list.
    #[must_use]
    pub fn skill_shelves(added: &str) -> Vec<Shelf> {
        let mut shelves = Shelf::default_skills();
        for shelf in Shelf::added_skills(added) {
            if !shelves.contains(&shelf) {
                shelves.push(shelf);
            }
        }
        shelves
    }

    /// Add what the shelf `wanted` has to show.
    pub fn add(&mut self, wanted: &Shelf, shown: Shown) {
        self.reading |= shown.reading();
        self.slow |= shown.slow();
        let failed = shown.failed();
        match shown.into_items() {
            Some(items) => self.items.extend(items),
            None if failed && !self.unread.iter().any(|name| name == wanted.source()) => {
                self.unread.push(wanted.source().into());
            }
            None => {}
        }
    }

    /// The MCP list: the registry's servers and the checked-in ones. Only
    /// what this box can start itself is listed, so an entry hosted by
    /// someone else, or one that names no package, is left out.
    #[must_use]
    pub fn mcps<Gate>(mut self) -> StoreList<Gate> {
        self.items.extend(CuratedMcp::items());
        self.items
            .retain(|item| LocalOnly::takes(item) && Launch::of(item).is_some());
        self.finish(StoreKind::Mcp, 200)
    }

    /// The services list: Docker Hub's, or the checked-in services while it
    /// does not answer.
    #[must_use]
    pub fn services<Gate>(mut self) -> StoreList<Gate> {
        if self.is_bare() {
            self.items = CuratedService::items();
        }
        self.finish(StoreKind::Service, 80)
    }

    /// The skills list: the repositories', or the checked-in skills while
    /// none answers.
    #[must_use]
    pub fn skills<Gate>(mut self, taken: &Taken) -> StoreList<Gate> {
        if self.is_bare() {
            self.items = CuratedSkill::items(taken);
        }
        self.finish(StoreKind::Skill, 96)
    }

    /// Nothing came back, and waiting longer would leave the page empty.
    fn is_bare(&self) -> bool {
        self.items.is_empty() && (!self.reading || self.slow)
    }

    fn finish<Gate>(self, kind: StoreKind, cap: usize) -> StoreList<Gate> {
        let items = Self::one_each(self.items, cap);
        StoreList::build()
            .kind(Some(kind))
            .total(items.len())
            .items(items)
            .gate(None)
            .refreshing(self.reading)
            .unread(self.unread)
            .done()
    }

    /// The first `cap` whole rows with an id of their own, by name.
    fn one_each(items: Vec<StoreItem>, cap: usize) -> Vec<StoreItem> {
        let mut seen = BTreeSet::new();
        let mut out: Vec<StoreItem> = items
            .into_iter()
            .filter(|item| {
                !item.id().is_empty() && !item.name().is_empty() && !item.install_ref().is_empty()
            })
            .filter(|item| seen.insert(item.id().clone()))
            .take(cap)
            .collect();
        out.sort_by_key(|item| item.name().to_ascii_lowercase());
        out
    }
}
