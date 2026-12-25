//! Which machines the buyer is still waiting for, and which they have had.

use crate::market::{now_secs, paid_live, Market, MarketError};
use crate::vms::VmOrder;

impl Market {
    /// Paid machine orders whose services exist, but whose replicas have not
    /// all been seen running: `(order id, replicas)`.
    pub async fn unproven_vms(&self) -> Vec<(String, u64)> {
        let now = now_secs();
        let state = self.state.lock().await;
        let live = state.orders.values().filter(|order| paid_live(order, now));
        let waits = |vm: &VmOrder| vm.running() && !vm.delivered();
        live.filter(|order| order.vm.as_ref().is_some_and(waits))
            .map(|order| (order.id.clone(), order.quantity))
            .collect()
    }

    /// Record that every replica of `order_id` runs, which is what its
    /// seller is paid for.
    pub(crate) async fn mark_vm_ran(&self, order_id: &str) -> Result<(), MarketError> {
        self.mark_machine(order_id, |vm| vm.set_ran(true)).await
    }
}
