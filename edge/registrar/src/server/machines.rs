//! Making, watching and switching off the machines the market sold
//! (`crate::machines`), on the mesh's Swarm.

use super::{vm, AppState};
use crate::action::Action;
use crate::engine::{Engine as _, EngineError, Services as _, Socket, Task};
use crate::error::ApiError;
use crate::machines::{Hosts, Label, Machine, Place, ReplicaStatus, Seen};
use crate::market::{Market, MarketError};
use crate::vms::{self, VmOpts, VmProvision};

mod delivery;

/// The mesh's Docker and the market whose machines run on it.
pub(super) struct Keeper<'a> {
    engine: Socket,
    market: &'a Market,
    opts: &'a VmOpts,
}

impl<'a> Keeper<'a> {
    /// # Errors
    /// The edge runs no mesh (`--engine-socket`).
    pub(super) fn of(
        st: &AppState,
        market: &'a Market,
        opts: &'a VmOpts,
    ) -> Result<Self, ApiError> {
        let socket = st.opts.engine_socket().as_deref();
        let engine = Socket::at(socket.ok_or(MarketError::Unconfigured)?)?;
        Ok(Self {
            engine,
            market,
            opts,
        })
    }

    /// The machine half of the market's reconcile pass: drop uploads whose
    /// ticket ran out, make every paid order's machines, switch a lapsed
    /// order's off, and publish the routes of the live ones. Each step can
    /// be done twice; disks are never deleted here.
    pub(super) async fn pass(st: &AppState, market: &Market) {
        let Some(opts) = market.vm_opts() else {
            return;
        };
        vm::sweep(market, opts).await;
        let pending = market.pending_vms().await;
        let lapsed = market.lapsed_vms().await;
        let unproven = market.unproven_vms().await;
        let rented = market.machine_places().await; // their boxes may join again
        if !(rented.is_empty() && pending.is_empty() && lapsed.is_empty()) {
            match Keeper::of(st, market, opts) {
                Ok(keeper) => {
                    let windows = st.reg.compute_windows().await;
                    Hosts::new(&windows).write_on(&keeper.engine).await;
                    keeper.fulfil(pending, lapsed).await;
                    keeper.prove(unproven).await;
                }
                Err(why) => tracing::error!(
                    target: Action::Market.target(),
                    "{} machine order(s) cannot be started and {} cannot be stopped: {why}",
                    pending.len(),
                    lapsed.len(),
                ),
            }
        }
        if opts.domain().is_some() {
            let routes = crate::config::Routes::to_machines(&market.vm_routes().await);
            if st.discovery.set_vms(routes) {
                tracing::info!(target: Action::Market.target(), "machine routes changed");
            }
        }
    }

    async fn fulfil(&self, pending: Vec<VmProvision>, lapsed: Vec<(String, u64)>) {
        for order in pending {
            match self.start(&order).await {
                Ok(()) => tracing::info!(
                    target: Action::Market.target(),
                    "started {} replica(s) of order {} on {}",
                    order.replicas(),
                    order.order_id(),
                    order.host(),
                ),
                Err(why) => tracing::error!(
                    target: Action::Market.target(),
                    "starting machines for order {}: {why}",
                    order.order_id(),
                ),
            }
        }
        for (order_id, replicas) in lapsed {
            match self.stop(&order_id, replicas).await {
                Ok(false) => {} // still shutting down; the next pass looks again
                Ok(true) => tracing::info!(
                    target: Action::Market.target(),
                    "stopped the {replicas} replica(s) of lapsed order {order_id}; their disks are kept",
                ),
                Err(why) => tracing::error!(
                    target: Action::Market.target(),
                    "stopping machines of lapsed order {order_id}: {why}",
                ),
            }
        }
    }

    /// Choose the places, keep the cloud-init as a secret, make a service
    /// per replica. A service that exists is one an earlier pass made.
    async fn start(&self, order: &VmProvision) -> Result<(), ApiError> {
        let places = self.market.place_machines(order).await?;
        let places = places.ok_or(MarketError::Invalid("the box has no free place"))?;
        let stem = vms::stem(order.order_id());
        let secret = match order.user_data() {
            Some(text) => {
                let labels = Label::both(&stem);
                Some(
                    self.engine
                        .keep_sealed(&stem, &labels, text.as_bytes())
                        .await?,
                )
            }
            None => None,
        };
        let secret = secret.as_deref().map(|id| (stem.as_str(), id));
        let names = vms::replica_names(order.order_id(), order.replicas());
        for (name, place) in names.iter().zip(places) {
            let spec = self.machine(order, name, place, secret).spec(&stem);
            match self.engine.create_service(spec).await {
                Err(why) if !why.is_taken() => return Err(why.into()),
                _ => {}
            }
        }
        Ok(self.market.mark_vm_created(order.order_id()).await?)
    }

    fn machine<'b>(
        &self,
        order: &'b VmProvision,
        name: &'b str,
        place: Place,
        secret: Option<(&'b str, &'b str)>,
    ) -> Machine<'b> {
        Machine::build()
            .order(order)
            .shape(self.opts.shape())
            .name(name)
            .place(place)
            .secret(secret)
            .emulate(self.opts.emulate())
            .done()
    }

    /// Scale every replica to nothing; whether the last one is off. Until
    /// then a guest still answers at its place, so no other order gets it.
    /// One the operator removed is off.
    async fn stop(&self, order_id: &str, replicas: u64) -> Result<bool, ApiError> {
        let mut off = true;
        for name in vms::replica_names(order_id, replicas) {
            let left = match self.engine.scale(&name, 0).await {
                Ok(()) => {
                    let asked = serde_json::json!({ "service": [name] });
                    self.engine.tasks(asked).await?
                }
                Err(why) if why.is_gone() => Vec::new(),
                Err(why) => return Err(why.into()),
            };
            off &= left.iter().all(Task::is_over);
        }
        if off {
            self.market.mark_vm_halted(order_id).await?;
        }
        Ok(off)
    }

    /// What each replica of `orders` is doing.
    ///
    /// # Errors
    /// The mesh does not answer.
    pub(super) async fn statuses(
        &self,
        orders: Vec<(String, u64)>,
    ) -> Result<Vec<(String, Vec<ReplicaStatus>)>, EngineError> {
        let label = format!("{}=true", Label::Managed.key());
        let mut seen = Seen::new(self.engine.services_labelled(&label).await?, Vec::new());
        let ids = seen.services().iter().map(|service| service["ID"].clone());
        let ids: Vec<serde_json::Value> = ids.collect();
        if !ids.is_empty() {
            let filters = serde_json::json!({ "service": ids });
            seen.set_tasks(self.engine.tasks(filters).await?);
        }
        let told = orders.into_iter().map(|(order_id, replicas)| {
            let names = vms::replica_names(&order_id, replicas);
            (order_id, seen.statuses(names))
        });
        Ok(told.collect())
    }
}
