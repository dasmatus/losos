//! A DNS server for the tests.

use super::{answer, Doh, Records};
use axum::routing::get;
use axum::Router;
use std::sync::Arc;
use tokio::sync::oneshot;

impl Doh {
    pub(super) async fn start() -> Self {
        let records: Records = Arc::default();
        let app = Router::new()
            .route("/dns-query", get(answer))
            .with_state(records.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let (stop, rx) = oneshot::channel::<()>();
        tokio::spawn(async move {
            let _ = axum::serve(listener, app)
                .with_graceful_shutdown(async move {
                    let _ = rx.await;
                })
                .await;
        });
        Self {
            url: format!("http://127.0.0.1:{port}/dns-query"),
            records,
            stop: Some(stop),
        }
    }

    pub(super) fn set(&self, name: &str, rtype: &str, answers: &[(u16, &str)]) {
        self.set_validated(name, rtype, answers, true);
    }

    /// `validated` false: the zone's signatures do not chain to the root
    /// (no DS at the parent), so the resolver leaves the AD bit off.
    pub(super) fn set_validated(
        &self,
        name: &str,
        rtype: &str,
        answers: &[(u16, &str)],
        validated: bool,
    ) {
        self.records.lock().unwrap().insert(
            (name.to_string(), rtype.to_string()),
            (
                answers
                    .iter()
                    .map(|(t, d)| (*t, (*d).to_string()))
                    .collect(),
                validated,
            ),
        );
    }
}
