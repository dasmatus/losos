//! The market's record of the storage it sold: which orders are to be made,
//! where each one is, which are over.

use subtle::ConstantTimeEq as _;

use super::{now_secs, paid_live, Kind, MarketState, OpenDoor, Order, OrderStatus};
use crate::storage::{Berth, Bought, Links, StorageOrder};

mod door;
mod keep;

/// A server the edge asks whether it answers, and how to sign in to it.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(order_id, password, answered), copy(berth), build)]
pub struct Watched {
    order_id: String,
    berth: Berth,
    password: String,
    /// It answered before, so silence now is a fault and not a slow start.
    answered: bool,
}

/// A storage order that ran out, and whether it was ever the buyer's to use.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get)]
pub struct Lapsed {
    order_id: String,
    answered: bool,
    stopped: bool,
}

impl Order {
    /// What the edge knows of a paid order's server.
    pub(super) fn stored(&self) -> Option<&StorageOrder> {
        let sold = self.kind == Kind::Storage && self.status == OrderStatus::Paid;
        self.storage.as_ref().filter(|_| sold)
    }

    /// Whether the seller's disk may still hold this order's volume. Nothing
    /// deletes it when the month ends, since it is the buyer's data, so its
    /// room is not sold twice.
    pub(super) fn holds_volume(&self) -> bool {
        self.stored().is_some_and(StorageOrder::holds_room)
    }

    /// The buyer has had their storage: its server answered.
    pub(super) fn is_stored(&self) -> bool {
        self.stored().is_some_and(StorageOrder::answered)
    }

    /// Paid, running and answered at least once: what the edge watches, and
    /// what a silent day is refunded for.
    pub(crate) fn is_watched(&self, now: u64) -> bool {
        self.is_stored() && self.stored().is_some_and(StorageOrder::runs) && paid_live(self, now)
    }
}

impl MarketState {
    /// Paid, live storage orders without a service yet.
    #[must_use]
    pub fn pending_storage(&self, now: u64) -> Vec<Bought> {
        let sold = self.orders.values().filter(|order| {
            let made = order.stored().is_some_and(StorageOrder::runs);
            order.kind == Kind::Storage && paid_live(order, now) && !made
        });
        sold.map(|order| {
            Bought::build()
                .order_id(order.id.clone())
                .host(order.seller.clone())
                .gib(order.quantity)
                .done()
        })
        .collect()
    }

    /// The servers that should be up, each with the edge's password for it.
    #[must_use]
    pub fn watched_storage(&self, now: u64) -> Vec<Watched> {
        let live = self.orders.values().filter(|order| paid_live(order, now));
        live.filter_map(|order| {
            let stored = order.stored().filter(|stored| stored.runs())?;
            Some(Watched {
                order_id: order.id.clone(),
                berth: stored.berth(),
                password: self.doors.get(&order.id)?.upstream.clone(),
                answered: stored.answered(),
            })
        })
        .collect()
    }

    /// Storage orders that ran out or were paid back, until their service is
    /// gone.
    #[must_use]
    pub fn lapsed_storage(&self, now: u64) -> Vec<Lapsed> {
        let over = self.orders.values().filter(|order| !paid_live(order, now));
        over.filter_map(|order| {
            let stored = order.stored().filter(|stored| stored.holds_room())?;
            Some(Lapsed {
                order_id: order.id.clone(),
                answered: stored.answered(),
                stopped: !stored.occupies(),
            })
        })
        .collect()
    }

    /// Every berth in use, by the box that has it: what a new order must
    /// keep clear of, and what the tunnel has to carry.
    #[must_use]
    pub fn storage_berths(&self) -> Vec<(String, Berth)> {
        let taken = self.orders.values().filter_map(|order| {
            let stored = order.stored().filter(|stored| stored.occupies())?;
            Some((order.seller.clone(), stored.berth()))
        });
        taken.collect()
    }

    /// Whether `seller`'s box can hold one more storage order.
    pub(super) fn has_berth(&self, seller: &str, now: u64) -> bool {
        let orders = self.orders.values();
        let here = orders.filter(|order| order.kind == Kind::Storage && order.seller == seller);
        here.filter(|order| order.holds_units(now)).count() < Berth::per_box()
    }

    /// What is behind `order_id`'s backup door, when `hash` is its key, the
    /// month still runs and the server has answered. The comparison takes
    /// the same time however much of the key matches.
    #[must_use]
    pub fn open_door(&self, order_id: &str, hash: &str, now: u64) -> Option<OpenDoor> {
        let door = self
            .doors
            .get(order_id)
            .filter(|door| !door.key.is_empty())?;
        if !bool::from(door.key.as_bytes().ct_eq(hash.as_bytes())) {
            return None;
        }
        let order = self
            .orders
            .get(order_id)
            .filter(|order| order.is_watched(now))?;
        Some(OpenDoor {
            berth: order.stored()?.berth(),
            upstream: door.upstream.clone(),
        })
    }
}

impl super::Market {
    /// The edge's own ends of the way to what it sold.
    pub(crate) fn storage_links(&self) -> Links {
        self.opts.storage
    }

    /// See [`MarketState::pending_storage`].
    pub async fn pending_storage(&self) -> Vec<Bought> {
        self.state.lock().await.pending_storage(now_secs())
    }

    /// See [`MarketState::watched_storage`].
    pub async fn watched_storage(&self) -> Vec<Watched> {
        self.state.lock().await.watched_storage(now_secs())
    }

    /// See [`MarketState::lapsed_storage`].
    pub async fn lapsed_storage(&self) -> Vec<Lapsed> {
        self.state.lock().await.lapsed_storage(now_secs())
    }

    /// See [`MarketState::storage_berths`].
    pub async fn storage_berths(&self) -> Vec<(String, Berth)> {
        self.state.lock().await.storage_berths()
    }
}

#[cfg(test)]
mod tests;
