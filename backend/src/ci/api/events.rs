//! The events socket: LosOS Repos's `POST /events` (`crate::forge::events`).
//! Its directory is open to the `losos-ci-events` group, which LosOS Repos
//! is in.

use super::Shared;
use crate::ci::dispatch;
use actix_web::{web, HttpResponse};
use serde_json::Value;

/// The route of the events socket.
pub(super) struct Events;

impl Events {
    pub(super) fn routes(cfg: &mut web::ServiceConfig) {
        cfg.route(
            "/events",
            web::post()
                .to(|ci: Shared, body: web::Json<Value>| async move { Events::hear(&ci, &body) }),
        );
    }

    fn hear(ci: &Shared, body: &Value) -> HttpResponse {
        let Some(event) = dispatch::parse_event(body) else {
            return HttpResponse::NoContent().finish();
        };
        // Answer LosOS Repos at once; reading the commit and planning is ours.
        let ci = ci.get_ref().clone();
        std::thread::spawn(move || {
            if let Err(error) = ci.on_event(&event) {
                tracing::warn!(target: "ci", "{}/{}: {error:#}", event.owner(), event.repo());
            }
        });
        HttpResponse::Accepted().finish()
    }
}
