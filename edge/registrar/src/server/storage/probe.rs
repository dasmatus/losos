//! Asking each sold volume's server whether it answers.
//!
//! A signed request through the tunnel succeeds only with the volume mounted.
//! One silent for too long ends its order like an offline box does
//! (`crate::slots::refund_volume_down`).

use std::collections::BTreeMap;

use axum::http::StatusCode;

use super::Door;
use crate::action::Action;
use crate::market::Watched;
use crate::storage::StoreServer;

/// What one round of asking found.
#[derive(Default)]
pub(super) struct Answers {
    /// By order: did it answer.
    pub(super) by_order: BTreeMap<String, bool>,
    /// The edge's own end of a tunnel was not there for a server that
    /// answered before, so silence says nothing about the boxes.
    pub(super) blind: bool,
}

/// What one server said.
enum Said {
    Something,
    Nothing,
    /// Nobody listens at the edge's own port.
    NoTunnel,
}

impl Door {
    /// Ask every server at once: one that hangs holds the pass up for its
    /// own ten seconds and nobody else's.
    pub(super) async fn ask_all(&self, watched: &[Watched]) -> Answers {
        let asked = watched.iter().map(|server| self.ask(server));
        let said = futures_util::future::join_all(asked).await;
        let mut answers = Answers::default();
        for (server, said) in watched.iter().zip(said) {
            answers.blind |= server.answered && matches!(said, Said::NoTunnel);
            let up = matches!(said, Said::Something);
            answers.by_order.insert(server.order_id.clone(), up);
        }
        answers
    }

    async fn ask(&self, server: &Watched) -> Said {
        let request = self
            .probe
            .get(format!("{}/", server.berth.url()))
            .basic_auth(StoreServer::user(), Some(&server.password));
        match request.send().await {
            // Whoever does not know the password is not the order's server.
            Ok(answer) if answer.status() == StatusCode::UNAUTHORIZED => Said::Nothing,
            Ok(_) => Said::Something,
            Err(why) => {
                if server.answered {
                    tracing::warn!(
                        target: Action::Market.target(),
                        "order {}: the bought volume did not answer: {why}",
                        server.order_id,
                    );
                }
                if why.is_connect() {
                    Said::NoTunnel
                } else {
                    Said::Nothing
                }
            }
        }
    }
}
