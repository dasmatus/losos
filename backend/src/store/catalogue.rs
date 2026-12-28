//! The lists the Store's pages show, read off the shelves the box keeps.

use super::{Gathered, Look, OnBox, ServiceList, Shelf, StoreList};
use crate::losos::Losos;
use crate::store::templates::Template;

/// The box's catalogues.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Catalogue;

impl Catalogue {
    /// `GET /api/store/mcps`: the checked-in servers and the registry's.
    pub fn mcps<L: Losos + ?Sized>(losos: &mut L, look: Look) -> StoreList {
        Self::of(losos, &[Shelf::Mcps], look).mcps()
    }

    /// `GET /api/store/services`: Docker Hub, or the checked-in services
    /// while it does not answer.
    pub fn services<L: Losos + ?Sized>(losos: &mut L, look: Look) -> StoreList {
        Self::of(losos, &Gathered::service_shelves(), look).services()
    }

    /// [`Self::services`] with the accounts a service may run as now.
    ///
    /// # Errors
    /// The box's settings cannot be read.
    pub fn services_with_accounts<L: Losos + ?Sized>(
        losos: &mut L,
        look: Look,
    ) -> anyhow::Result<ServiceList> {
        let run_as = OnBox::accounts(losos)?.open();
        let list = Self::services(losos, look);
        Ok(ServiceList::new(list, run_as))
    }

    /// `GET /api/store/skills`: the default repositories and those in
    /// `added`, a comma or space separated list.
    pub fn skills<L: Losos + ?Sized>(losos: &mut L, added: &str, look: Look) -> StoreList {
        Self::of(losos, &Gathered::skill_shelves(added), look).skills(&OnBox::taken())
    }

    /// `GET /api/store/templates`.
    #[must_use]
    pub fn templates() -> StoreList {
        Template::catalogue()
    }

    /// Look at every shelf. A look that waits starts every read first, so
    /// the reads run beside each other and not in turn.
    fn of<L: Losos + ?Sized>(losos: &mut L, shelves: &[Shelf], look: Look) -> Gathered {
        if look == Look::Wait {
            for shelf in shelves {
                losos.store_shelf(shelf, Look::Now);
            }
        }
        let mut list = Gathered::default();
        for shelf in shelves {
            list.add(shelf, losos.store_shelf(shelf, look));
        }
        list
    }
}
