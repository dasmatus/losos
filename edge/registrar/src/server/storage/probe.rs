//! Asking each sold volume's server whether it answers.
//!
//! A signed request through the tunnel succeeds only with the volume mounted.
//! One silent for too long ends its order like an offline box does
//! (`crate::slots::refund_volume_down`).

use std::collections::BTreeMap;

use axum::http::StatusCode;

use super::{AppState, Door};
use crate::action::Action;
use crate::market::Watched;
use crate::storage::{Links, StoreServer};

/// What one round of asking found.
#[derive(Default, losos_fields::Fields)]
#[fields(get)]
pub(super) struct Answers {
    /// By order: did it answer.
    by_order: BTreeMap<String, bool>,
    /// A server that answered before has no port on this edge. The tunnel
    /// opens one only while the box's link holds it, so the box is gone, or
    /// the tunnel itself is ([`Door::can_look`]).
    shut: bool,
}

/// What one server said.
enum Said {
    Something,
    Nothing,
    /// Nobody listens at the edge's own port.
    Shut,
}

impl Door {
    /// Ask every server at once: one that hangs holds the pass up for its
    /// own ten seconds and nobody else's.
    pub(super) async fn ask_all(&self, watched: &[Watched]) -> Answers {
        let asked = watched.iter().map(|server| self.ask(server));
        let said = futures_util::future::join_all(asked).await;
        let mut answers = Answers::default();
        for (server, said) in watched.iter().zip(said) {
            answers.shut |= server.answered() && matches!(said, Said::Shut);
            let up = matches!(said, Said::Something);
            answers.by_order.insert(server.order_id().clone(), up);
        }
        answers
    }

    /// Whether silence says anything about the boxes: the edge's own tunnel
    /// takes connections, and some box, any box, was heard of late. One box
    /// that drops its tunnel cannot make this false for the rest.
    pub(super) async fn can_look(st: &AppState, links: Links) -> bool {
        links.is_tunnel_up().await && !st.reg.alive(st.opts.heartbeat_ttl()).await.is_empty()
    }

    async fn ask(&self, server: &Watched) -> Said {
        let request = self
            .probe
            .head(format!("{}/config", server.berth().url()))
            .basic_auth(StoreServer::user(), Some(server.password()));
        match request.send().await {
            // The repository's one file is there, or not made yet. Whoever
            // refuses the password is not the order's server, and one that
            // cannot read its disk serves nobody.
            Ok(answer) if answer.status().is_success() => Said::Something,
            Ok(answer) if answer.status() == StatusCode::NOT_FOUND => Said::Something,
            Ok(_) => Said::Nothing,
            Err(why) => {
                if server.answered() {
                    tracing::warn!(
                        target: Action::Market.target(),
                        "order {}: the bought volume did not answer: {why}",
                        server.order_id(),
                    );
                }
                if why.is_connect() {
                    Said::Shut
                } else {
                    Said::Nothing
                }
            }
        }
    }
}
