//! The side files a reconcile pass publishes beside the routes: every
//! public name of each box, the inference ports, Tor and I2P, the zone and
//! the mesh's compute windows. None of them is fatal to the pass.

use std::collections::{BTreeMap, HashSet};
use std::path::Path;

use super::{
    domains_of, llm, reconcile_hidden, write_if_changed, write_zone, AppState, RelayRoute,
    COMPUTE_WINDOWS_FILE_MODE,
};
use crate::action::Action;
use crate::config::TenantView;
use crate::window;
use crate::zone::ZoneNames;

impl AppState {
    /// On a spoke, the names the hub routes to each box behind it: the box
    /// needs a certificate for those too when it ends TLS itself, though
    /// this edge routes nothing by them. No file is none.
    pub(super) async fn hub_hosts(&self) -> BTreeMap<String, Vec<String>> {
        let mut hub_hosts: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let hub_routes = Path::new(self.opts.registry_path()).with_file_name("hub-routes.json");
        if let Ok(text) = tokio::fs::read(&hub_routes).await {
            let rows: Vec<RelayRoute> = serde_json::from_slice(&text).unwrap_or_default();
            for row in rows {
                hub_hosts
                    .entry(row.id().clone())
                    .or_default()
                    .push(row.into_domain());
            }
        }
        hub_hosts
    }

    /// Every public name of each live box, for the heartbeat's answer to a
    /// box that ends TLS itself (`crate::passthrough`), and no HTTPS record
    /// at those names: the edge can offer neither ECH nor HTTP/3 there.
    pub(super) fn publish_box_names(
        &self,
        live: &[TenantView],
        extra_hosts: &BTreeMap<String, Vec<String>>,
        hub_hosts: &BTreeMap<String, Vec<String>>,
        zone_names: &mut ZoneNames,
    ) {
        let zone = domains_of(self)
            .ok()
            .map(|store| store.opts().zone().clone());
        let mut box_names: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for t in live {
            let mut names = vec![t.hostname().clone()];
            names.extend(extra_hosts.get(t.id()).into_iter().flatten().cloned());
            let names = crate::passthrough::clean(names);
            if t.tls().is_some() {
                if let Some(zone) = &zone {
                    for name in &names {
                        zone_names.skip_https(name, zone);
                    }
                }
            }
            let mut told = names;
            told.extend(hub_hosts.get(t.id()).into_iter().flatten().cloned());
            box_names.insert(t.id().clone(), crate::passthrough::clean(told));
        }
        self.discovery.set_names(box_names);
    }

    /// A box lending memory to AI models gets its second tunnel service.
    pub(super) async fn assign_llm_ports(&self, live: &mut [TenantView]) {
        let Some(inference) = &self.inference else {
            return;
        };
        let lending: HashSet<String> = llm::lenders_of(self)
            .await
            .into_iter()
            .map(|(id, _, _)| id)
            .collect();
        for t in live {
            if lending.contains(t.id()) {
                t.set_llm_port(inference.llm_port(t.tunnel_port()));
            }
        }
    }

    /// A box gets a tunnel service for each machine it hosts and each
    /// storage order it sold, and one for its T3 Code worker.
    pub(super) async fn assign_rented(&self, live: &mut [TenantView]) {
        if let Some(t3code) = &self.t3code {
            t3code.assign(live);
        }
        let Some(market) = &self.market else {
            return;
        };
        let machines = market.machine_places().await.into_iter();
        let machines = machines.map(|(host, place)| (place.tunnel_service(&host), place, host));
        let storage = market.storage_berths().await.into_iter();
        let storage =
            storage.map(|(host, berth)| (berth.tunnel_service(&host), berth.value(), host));
        for (service, place, host) in machines.chain(storage) {
            if let Some(t) = live.iter_mut().find(|t| *t.id() == host) {
                t.rented_mut().push((service, place.edge_port()));
            }
        }
    }

    /// Tor and I2P (`crate::hidden`): never fatal, like the zone. A box whose
    /// address is not made yet is routed on a later tick.
    pub(super) async fn publish_hidden(&self, live: &[TenantView]) -> bool {
        let Some(hidden) = self.opts.hidden() else {
            return false;
        };
        match reconcile_hidden(hidden, &self.discovery, live).await {
            Ok(changed) => changed,
            Err(e) => {
                tracing::error!(target: Action::Reconcile.target(), "Tor and I2P routes: {e:?}");
                false
            }
        }
    }

    /// Never fatal: a zone that cannot be written costs DNS answers, not
    /// tunnels.
    pub(super) async fn publish_zone(&self, names: &ZoneNames) -> bool {
        match write_zone(self, names).await {
            Ok(changed) => changed,
            Err(e) => {
                tracing::error!(target: Action::Domains.target(), "writing the zone failed: {e:?}");
                false
            }
        }
    }

    /// The mesh half, published last and never fatal. With no join yet the
    /// file is `{"nodes": []}`, which the taint timer needs to lift a taint
    /// it set earlier. Idle nodes are live and never persisted: after a
    /// restart "nobody" is the safe answer. The window count and whether
    /// the file changed.
    pub(super) async fn publish_windows(&self) -> (usize, bool) {
        let windows = self.reg.compute_windows().await;
        let idle = self.reg.idle_nodes(self.opts.heartbeat_ttl()).await;
        let changed = match write_if_changed(
            Path::new(self.opts.compute_windows_file()),
            &window::render(&windows, &idle),
            COMPUTE_WINDOWS_FILE_MODE,
        )
        .await
        {
            Ok(changed) => changed,
            Err(e) => {
                tracing::error!(
                    target: Action::Reconcile.target(),
                    "writing {} failed: {e:?}",
                    self.opts.compute_windows_file(),
                );
                false
            }
        };
        (windows.len(), changed)
    }
}
