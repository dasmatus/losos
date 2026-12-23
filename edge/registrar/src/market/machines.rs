//! The market's record of its virtual machines: which are to be made, where
//! each one is, which are over.

use super::{
    holds_replicas, holds_volume, lapsed_vms, now_secs, paid_live, pending_live, pending_vms, Kind,
    Listing, Market, MarketError, MarketState, Order,
};
use crate::machines::{Place, Places};
use crate::vms::{self, VmOrder, VmProvision};

impl VmOrder {
    /// Made as Swarm services. An order from before machines had places was
    /// not: what ran it is gone, so it is made anew or paid back.
    #[must_use]
    pub fn made(&self) -> bool {
        self.created && !self.places.is_empty()
    }

    /// Made and not switched off again.
    #[must_use]
    pub fn running(&self) -> bool {
        self.made() && !self.halted
    }

    /// Holds its places: from the moment they are written down, which is
    /// before its first replica is made, until every replica is off.
    #[must_use]
    pub fn occupies(&self) -> bool {
        !self.places.is_empty() && !self.halted
    }
}

impl Order {
    /// Sold, held by a live checkout, or still occupied by what it bought.
    pub(super) fn holds_units(&self, now: u64) -> bool {
        paid_live(self, now)
            || pending_live(self, now)
            || holds_volume(self)
            || holds_replicas(self)
    }
}

impl MarketState {
    /// How many units the box behind `listing` has room for. All of its
    /// machine listings share its places; the other kinds have no such limit.
    pub(super) fn room_for(&self, listing: &Listing, now: u64) -> u64 {
        if listing.kind != Kind::Vm {
            return u64::MAX;
        }
        let hosted = |order: &&Order| order.kind == Kind::Vm && order.seller == listing.seller;
        let orders = self.orders.values().filter(hosted);
        let held = orders.filter(|order| order.holds_units(now));
        Place::per_box().saturating_sub(held.map(|order| order.quantity).sum())
    }
}

impl Market {
    /// Machine orders that are paid and live but have no replicas yet.
    pub async fn pending_vms(&self) -> Vec<VmProvision> {
        let Some(opts) = self.vm_opts() else {
            return Vec::new();
        };
        let Ok(catalogue) = self.vm_catalogue() else {
            return Vec::new();
        };
        let state = self.state.lock().await;
        pending_vms(&state, now_secs(), |order, vm| {
            opts.resolve(&catalogue, &state.uploads, &order.buyer, &vm.image)
        })
    }

    /// Lapsed machine orders with a replica that may still run, one whose
    /// making stopped halfway included: `(order id, replicas)`.
    pub async fn lapsed_vms(&self) -> Vec<(String, u64)> {
        lapsed_vms(&*self.state.lock().await, now_secs())
    }

    /// The places of an order's replicas, written down before the first is
    /// made so a later pass goes on with them. `None` when there is no room.
    ///
    /// # Errors
    /// The ledger cannot be written.
    pub(crate) async fn place_machines(
        &self,
        order: &VmProvision,
    ) -> Result<Option<Vec<Place>>, MarketError> {
        let Some(opts) = self.vm_opts() else {
            return Err(MarketError::Unconfigured);
        };
        let mut state = self.state.lock().await;
        let mut taken = Places::default();
        for held in state.orders.values() {
            let Some(vm) = held.vm.as_ref().filter(|vm| vm.occupies()) else {
                continue;
            };
            if held.id == order.order_id {
                return Ok(Some(vm.places.clone()));
            }
            let here = vm.places.iter().map(|place| (held.seller.clone(), *place));
            taken.taken.extend(here);
        }
        let Some(places) = taken.free(&order.host, order.replicas, opts.edge_ports) else {
            return Ok(None);
        };
        let mut next = state.clone();
        if let Some(vm) = Self::machine_of(&mut next.orders, &order.order_id) {
            vm.created = vm.made();
            vm.places.clone_from(&places);
        }
        self.commit(&mut state, next).await?;
        Ok(Some(places))
    }

    fn machine_of<'a>(
        orders: &'a mut std::collections::BTreeMap<String, Order>,
        order_id: &str,
    ) -> Option<&'a mut VmOrder> {
        orders.get_mut(order_id)?.vm.as_mut()
    }

    /// Record that every replica of `order_id` exists.
    pub(crate) async fn mark_vm_created(&self, order_id: &str) -> Result<(), MarketError> {
        self.mark_machine(order_id, |vm| vm.created = true).await
    }

    /// Record that every replica of a lapsed `order_id` is switched off,
    /// which returns them to the listing and frees their places.
    pub(crate) async fn mark_vm_halted(&self, order_id: &str) -> Result<(), MarketError> {
        self.mark_machine(order_id, |vm| vm.halted = true).await
    }

    async fn mark_machine(
        &self,
        order_id: &str,
        change: impl FnOnce(&mut VmOrder) + Send,
    ) -> Result<(), MarketError> {
        let mut state = self.state.lock().await;
        let mut next = state.clone();
        let Some(vm) = Self::machine_of(&mut next.orders, order_id) else {
            return Ok(());
        };
        change(vm);
        self.commit(&mut state, next).await
    }

    /// `(hostname, one URL per replica)` for every live machine order the
    /// edge publishes, sorted, for Traefik.
    pub async fn vm_routes(&self) -> Vec<(String, Vec<String>)> {
        let Some(domain) = self.vm_domain() else {
            return Vec::new();
        };
        let now = now_secs();
        let state = self.state.lock().await;
        let live = state.orders.values().filter(|order| paid_live(order, now));
        let mut routes: Vec<(String, Vec<String>)> = live
            .filter_map(|order| {
                let vm = order.vm.as_ref().filter(|vm| vm.running())?;
                let urls = vm.places.iter().map(|place| place.url()).collect();
                Some((format!("{}.{domain}", vms::stem(&order.id)), urls))
            })
            .collect();
        routes.sort();
        routes
    }

    /// Every running machine's place, by the box that hosts it: what the
    /// tunnel has to carry.
    pub async fn machine_places(&self) -> Vec<(String, Place)> {
        let state = self.state.lock().await;
        let hosted = state.orders.values().filter_map(|order| {
            let vm = order.vm.as_ref().filter(|vm| vm.running())?;
            Some(vm.places.iter().map(|place| (order.seller.clone(), *place)))
        });
        hosted.flatten().collect()
    }

    /// `buyer`'s machine orders that have replicas to report on:
    /// `(order id, replicas)`.
    pub async fn vm_orders_of(&self, buyer: &str) -> Vec<(String, u64)> {
        let state = self.state.lock().await;
        let bought = state.orders.values().filter(|order| {
            order.buyer == buyer
                && order.kind == Kind::Vm
                && order.status == super::OrderStatus::Paid
                && order.vm.as_ref().is_some_and(VmOrder::made)
        });
        bought
            .map(|order| (order.id.clone(), order.quantity))
            .collect()
    }
}

#[cfg(test)]
mod refunds;
#[cfg(test)]
mod tests;
