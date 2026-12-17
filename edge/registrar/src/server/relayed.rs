//! What a spoke's `/relay` call does to the custom domains' route table:
//! the boxes whose relay pass holds are bound to the spoke, and the spoke
//! hears back the domains routed to its boxes.

use std::collections::{HashMap, HashSet};

use super::{RelayReq, RelayRoute, RouteTable};
use crate::action::Action;

impl RouteTable {
    /// Bind the `accepted` boxes of `req` whose pass is good here, and list
    /// the routes of the spoke's boxes.
    pub(super) fn vouch(&self, req: &RelayReq, accepted: &[(String, String)]) -> Vec<RelayRoute> {
        let now = crate::market::now_secs();
        let accepted_ids: HashSet<&str> = accepted.iter().map(|(id, _)| id.as_str()).collect();
        let vouched: HashMap<String, u64> = req
            .tenants
            .iter()
            .filter(|t| accepted_ids.contains(t.id.as_str()))
            .filter_map(|t| {
                let pass = t.pass.as_deref()?;
                if let Some(epoch) = self.key.verify(&t.id, pass, now) { Some((t.id.clone(), epoch)) } else {
                    tracing::info!(
                        target: Action::Relay.target(),
                        "spoke {}: the relay pass for {} is not good here (expired, or not this edge's)",
                        req.appliance_id,
                        t.id,
                    );
                    None
                }
            })
            .collect();
        self.bindings
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .record(&req.appliance_id, &vouched);
        self.last
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .values()
            .filter(|row| row.spoke == req.appliance_id)
            .map(|row| RelayRoute {
                id: row.tenant.clone(),
                domain: row.domain.clone(),
            })
            .collect()
    }
}
