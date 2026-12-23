//! Machines while the mesh has nothing to run them: no new listing or order
//! is taken, and a held payment for one is not released to its seller.

#[cfg(test)]
mod refunds;

use super::{now_secs, paid_live, Kind, Market, MarketError, MarketState};

impl Kind {
    /// Whether the market takes a listing or an order of this kind.
    ///
    /// # Errors
    /// [`MarketError::Conflict`] for a machine: nothing starts one yet.
    pub(crate) fn sellable(self) -> Result<(), MarketError> {
        match self {
            Kind::Storage | Kind::Compute => Ok(()),
            Kind::Vm => Err(MarketError::Conflict(
                "virtual machines are not available yet",
            )),
        }
    }
}

impl MarketState {
    /// Take back what the ledger says about machines a Kubernetes edge ran:
    /// a live order counts as not delivered, so its held payment goes back
    /// to the buyer, and a lapsed one frees its place. `true` if any changed.
    fn forget_machines(&mut self, now: u64) -> bool {
        let mut changed = false;
        for order in self.orders.values_mut() {
            let live = paid_live(order, now);
            let Some(vm) = order.vm.as_mut().filter(|vm| vm.created && !vm.halted) else {
                continue;
            };
            vm.created = !live;
            vm.halted = !live;
            vm.service_ip = None;
            changed = true;
        }
        changed
    }
}

impl Market {
    /// Run once at start: no machine of an earlier edge is running now.
    ///
    /// # Errors
    /// [`MarketError::Store`] when the ledger cannot be written.
    pub(crate) async fn forget_cluster_machines(&self) -> Result<(), MarketError> {
        let mut state = self.state.lock().await;
        let mut next = state.clone();
        if next.forget_machines(now_secs()) {
            self.commit(&mut state, next).await?;
        }
        Ok(())
    }

    /// Record that every replica of `order_id` and its Service exist.
    ///
    /// # Errors
    /// [`MarketError::Store`] when the ledger cannot be written.
    pub async fn mark_vm_created(
        &self,
        order_id: &str,
        service_ip: Option<String>,
    ) -> Result<(), MarketError> {
        let mut state = self.state.lock().await;
        let mut next = state.clone();
        match next.orders.get_mut(order_id).and_then(|o| o.vm.as_mut()) {
            Some(vm) => {
                vm.created = true;
                vm.service_ip = service_ip;
            }
            None => return Ok(()),
        }
        self.commit(&mut state, next).await
    }

    /// Record that every replica of a lapsed `order_id` is halted, which
    /// returns them to the listing.
    ///
    /// # Errors
    /// [`MarketError::Store`] when the ledger cannot be written.
    pub async fn mark_vm_halted(&self, order_id: &str) -> Result<(), MarketError> {
        let mut state = self.state.lock().await;
        let mut next = state.clone();
        match next.orders.get_mut(order_id).and_then(|o| o.vm.as_mut()) {
            Some(vm) => vm.halted = true,
            None => return Ok(()),
        }
        self.commit(&mut state, next).await
    }
}
