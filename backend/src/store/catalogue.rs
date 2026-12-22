//! The lists the Store's pages show, put together from the shelves the box
//! keeps and the rows checked in with it. A source that has not answered is
//! named in `unread`; the rest of the list does not wait for it.

use super::services::ServiceQuery;
use super::shelf::Shelf;
use super::shelves::{Look, Shown};
use super::{
    curated_skills, dedupe_and_cap, is_local_mcp, CuratedMcp, CuratedService, Launch, StoreItem,
    StoreKind, StoreList,
};
use crate::losos::Losos;

/// A list being put together, one shelf at a time.
#[derive(Debug, Default)]
pub struct Catalogue {
    items: Vec<StoreItem>,
    unread: Vec<String>,
    reading: bool,
    slow: bool,
}

impl Catalogue {
    /// `GET /api/store/mcps`: the checked-in servers and the registry's.
    /// Only what this box can start itself is listed, so an entry hosted by
    /// someone else, or one that names no package, is left out.
    pub fn mcps<L: Losos + ?Sized>(losos: &mut L, look: Look) -> StoreList {
        let mut list = Self::of(losos, &[Shelf::Mcps], look);
        list.items.extend(CuratedMcp::items());
        list.items
            .retain(|item| is_local_mcp(item) && Launch::of(item).is_some());
        list.finish(StoreKind::Mcp, 200)
    }

    /// `GET /api/store/services`: Docker Hub, or the checked-in services
    /// while it does not answer.
    pub fn services<L: Losos + ?Sized>(losos: &mut L, look: Look) -> StoreList {
        let shelves = ServiceQuery::every().map(Shelf::Services);
        let mut list = Self::of(losos, &shelves, look);
        if list.is_bare() {
            list.items = CuratedService::items();
        }
        list.finish(StoreKind::Service, 80)
    }

    /// `GET /api/store/skills`: the default repositories and those in
    /// `added`, a comma or space separated list.
    pub fn skills<L: Losos + ?Sized>(losos: &mut L, added: &str, look: Look) -> StoreList {
        let mut shelves = Shelf::default_skills();
        for shelf in Shelf::added_skills(added) {
            if !shelves.contains(&shelf) {
                shelves.push(shelf);
            }
        }
        let mut list = Self::of(losos, &shelves, look);
        if list.is_bare() {
            list.items = curated_skills();
        }
        list.finish(StoreKind::Skill, 96)
    }

    /// Look at every shelf. A look that waits starts every read first, so
    /// the reads run beside each other and not in turn.
    fn of<L: Losos + ?Sized>(losos: &mut L, shelves: &[Shelf], look: Look) -> Self {
        if look == Look::Wait {
            for shelf in shelves {
                losos.store_shelf(shelf, Look::Now);
            }
        }
        let mut list = Self::default();
        for shelf in shelves {
            list.add(shelf, losos.store_shelf(shelf, look));
        }
        list
    }

    fn add(&mut self, wanted: &Shelf, shown: Shown) {
        self.reading |= shown.reading;
        self.slow |= shown.slow;
        match shown.items {
            Some(items) => self.items.extend(items),
            None if shown.failed && !self.unread.iter().any(|name| name == wanted.source()) => {
                self.unread.push(wanted.source().into());
            }
            None => {}
        }
    }

    /// Nothing came back, and waiting longer would leave the page empty.
    fn is_bare(&self) -> bool {
        self.items.is_empty() && (!self.reading || self.slow)
    }

    fn finish(self, kind: StoreKind, cap: usize) -> StoreList {
        let items = dedupe_and_cap(self.items, cap);
        StoreList {
            kind: Some(kind),
            total: items.len(),
            items,
            gate: None,
            refreshing: self.reading,
            unread: self.unread,
        }
    }
}
