//! Seeing that a sold machine runs, before its seller has earned anything.

use super::Keeper;
use crate::action::Action;
use crate::machines::ReplicaStatus;

impl Keeper<'_> {
    /// Mark each of `unproven` whose replicas all run as delivered. One that
    /// never gets there is paid back (`crate::slots::refund_undelivered`).
    pub(super) async fn prove(&self, unproven: Vec<(String, u64)>) {
        if unproven.is_empty() {
            return;
        }
        let seen = match self.statuses(unproven).await {
            Ok(seen) => seen,
            Err(why) => {
                return tracing::error!(
                    target: Action::Market.target(),
                    "the mesh does not say which machines run: {why}",
                )
            }
        };
        for (order_id, replicas) in seen {
            if !replicas.iter().all(ReplicaStatus::is_running) {
                continue;
            }
            match self.market.mark_vm_ran(&order_id).await {
                Ok(()) => tracing::info!(
                    target: Action::Market.target(),
                    "every machine of order {order_id} runs",
                ),
                Err(why) => tracing::error!(
                    target: Action::Market.target(),
                    "recording that order {order_id} runs: {why}",
                ),
            }
        }
    }
}
