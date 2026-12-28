//! Making, watching and switching off the storage the market sold
//! (`crate::storage`), on the mesh's Swarm.

use serde_json::json;

use super::{AppState, Door};
use crate::action::Action;
use crate::engine::{Engine as _, Services as _, Socket, Task};
use crate::error::ApiError;
use crate::machines::{Hosts, Label};
use crate::market::{Lapsed, Market, MarketError};
use crate::storage::{Bought, Stage, StoreServer};

/// The mesh's Docker and the market whose storage runs on it.
pub(in crate::server) struct Keeper<'a> {
    engine: Socket,
    market: &'a Market,
}

impl<'a> Keeper<'a> {
    /// The storage half of the market's reconcile pass: make every paid
    /// order's server, switch a lapsed one's off, and see that the rest
    /// answer. Each step can be done twice; volumes are never deleted here.
    pub(in crate::server) async fn pass(st: &AppState, market: &'a Market, max_gap: u64) {
        let pending = market.pending_storage().await;
        let lapsed = market.lapsed_storage().await;
        let watched = market.watched_storage().await;
        if !(pending.is_empty() && lapsed.is_empty() && watched.is_empty()) {
            match Self::of(st, market) {
                Ok(keeper) => {
                    let windows = st.reg.compute_windows().await;
                    Hosts::new(&windows).write_on(&keeper.engine).await;
                    keeper.start_all(pending).await;
                    keeper.stop_all(lapsed).await;
                }
                Err(why) => tracing::error!(
                    target: Action::Market.target(),
                    "{} storage order(s) cannot be started and {} cannot be stopped: {why}",
                    pending.len(),
                    lapsed.len(),
                ),
            }
        }
        if watched.is_empty() {
            return;
        }
        let answers = st.storage.ask_all(&watched).await;
        for server in watched.iter().filter(|server| !server.answered()) {
            if answers.by_order().get(server.order_id()) == Some(&true) {
                Self::note(
                    server.order_id(),
                    "answers; it is the buyer's now",
                    market.mark_storage_answered(server.order_id()).await,
                );
            }
        }
        let can_tell = !answers.shut() || Door::can_look(st, market.storage_links()).await;
        market
            .volumes_pass(answers.by_order(), can_tell, max_gap)
            .await;
    }

    fn of(st: &AppState, market: &'a Market) -> Result<Self, ApiError> {
        let socket = st.opts.engine_socket().as_deref();
        let engine = Socket::at(socket.ok_or(MarketError::Unconfigured)?)?;
        Ok(Self { engine, market })
    }

    async fn start_all(&self, pending: Vec<Bought>) {
        for order in pending {
            let done = self.start(&order).await;
            Self::note(order.order_id(), "is starting on its seller's box", done);
        }
    }

    async fn stop_all(&self, lapsed: Vec<Lapsed>) {
        for order in lapsed {
            match self.stop(&order).await {
                // Still shutting down, or nothing new: the next pass looks.
                Ok(None) => {}
                Ok(Some(Stage::Removed)) => {
                    Self::note::<ApiError>(order.order_id(), "is gone; its room is free", Ok(()));
                }
                Ok(Some(_)) => {
                    Self::note::<ApiError>(order.order_id(), "ended; its volume is kept", Ok(()));
                }
                Err(why) => Self::note(order.order_id(), "ended", Err(why)),
            }
        }
    }

    fn note<Why: std::fmt::Display>(order_id: &str, what: &str, done: Result<(), Why>) {
        match done {
            Ok(()) => tracing::info!(target: Action::Market.target(), "storage {order_id} {what}"),
            Err(why) => tracing::error!(
                target: Action::Market.target(),
                "storage {order_id}, {what}: {why}",
            ),
        }
    }

    /// Write its berth down, keep the password's line as a secret, make the
    /// service. One that exists is one an earlier pass made.
    async fn start(&self, order: &Bought) -> Result<(), ApiError> {
        let placed = self.market.place_storage(order.order_id()).await?;
        let (berth, password) = placed.ok_or(MarketError::Invalid("the box has no free place"))?;
        let labels = Label::both(&Bought::volume(order.order_id()));
        let name = Bought::server(order.order_id());
        let line = StoreServer::htpasswd(&password);
        let secret = self
            .engine
            .keep_sealed(&name, &labels, line.as_bytes())
            .await?;
        let server = StoreServer::build()
            .order(order)
            .berth(berth)
            .secret(&secret)
            .done();
        match self.engine.create_service(server.spec()).await {
            Err(why) if !why.is_taken() => return Err(why.into()),
            _ => {}
        }
        let made = self.market.mark_storage(order.order_id(), Stage::Made);
        Ok(made.await?)
    }

    /// Scale the server to nothing and, once it is off, shut its door. The
    /// buyer's volume stays until the operator removes the service, which
    /// says that its room is free again; an order that never worked holds
    /// nothing, so its service goes here. What stage that made new, if any.
    async fn stop(&self, order: &Lapsed) -> Result<Option<Stage>, ApiError> {
        let name = Bought::server(order.order_id());
        let gone = match self.engine.scale(&name, 0).await {
            Ok(()) => {
                let tasks = self.engine.tasks(json!({ "service": [name] })).await?;
                if !tasks.iter().all(Task::is_over) {
                    return Ok(None);
                }
                !order.answered()
            }
            Err(why) if why.is_gone() => true,
            Err(why) => return Err(why.into()),
        };
        let stage = if gone {
            self.engine.remove(format!("/services/{name}")).await?;
            self.engine.remove(format!("/secrets/{name}")).await?;
            Stage::Removed
        } else if order.stopped() {
            return Ok(None);
        } else {
            Stage::Stopped
        };
        self.market.mark_storage(order.order_id(), stage).await?;
        Ok(Some(stage))
    }
}
