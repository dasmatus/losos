//! The manage page's Statistics: reading Traefik's counters, and the document
//! of what they said.

use std::time::Duration;

use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::{IntoResponse, Response};
use axum::Json;

use super::{off, unauthorized, unix_now, AppState, Manage};
use crate::action::Action;
use crate::stats::{self, Reading};

impl Manage {
    /// Read Traefik's counters every [`stats::SCRAPE_EVERY`] for as long as the
    /// registrar runs. Spawned by `serve` when the page has a metrics URL.
    pub(super) async fn read_counters(&self) {
        let Some(url) = self.metrics.clone() else {
            return;
        };
        let mut tick = tokio::time::interval(stats::SCRAPE_EVERY);
        tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        let mut warned = false;
        loop {
            tick.tick().await;
            let read = async {
                let resp = self
                    .http
                    .get(&url)
                    // They are a few kilobytes on loopback.
                    .timeout(Duration::from_secs(5))
                    .send()
                    .await
                    .and_then(reqwest::Response::error_for_status)?;
                resp.text().await
            }
            .await;
            let now = unix_now();
            let mut ring = self
                .stats
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            match read {
                Ok(text) => {
                    ring.record(Reading::from_samples(&stats::parse(&text)), now);
                    warned = false;
                }
                Err(e) => {
                    if !warned {
                        tracing::warn!(target: Action::Serve.target(), "reading Traefik's metrics at {url}: {e}");
                        warned = true;
                    }
                    ring.failed(format!("Traefik's counters could not be read at {url}"));
                }
            }
        }
    }

    /// What Traefik counted: the Statistics page's document (`crate::stats`).
    pub(super) async fn statistics(State(st): State<AppState>, headers: HeaderMap) -> Response {
        let Some(manage) = st.manage.clone() else {
            return off();
        };
        if !manage.signed_in(&headers) {
            return unauthorized();
        }
        if manage.metrics.is_none() {
            return Json(serde_json::json!({
                "available": false,
                "reason": "this edge does not read Traefik's counters",
                "since": null,
                "totals": {}, "codes": {}, "protocols": {},
                "perMinute": [], "routes": [],
            }))
            .into_response();
        }
        let hosts = st.discovery.hosts_by_service();
        let doc = manage
            .stats
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .document(&hosts, unix_now());
        Json(doc).into_response()
    }
}
