//! `losos-ci serve`'s three sockets.
//!
//! The events socket hears LosOS Repos's pushes ([`events`]), the runner
//! socket is `losos-ci runner`'s ([`runner`]), and the page socket answers
//! the admin pages' `/ci/*`.

mod answer;
mod artifacts;
mod asker;
mod changes;
mod desktop;
mod events;
mod lending;
mod logs;
mod runner;
mod runs;
mod serve;
mod workflows;

pub use serve::Sockets;

use super::dispatch::Ci;
use actix_web::web;
use std::sync::Arc;

type Shared = web::Data<Arc<Ci>>;

/// The page socket, root's only: lososd's `ci` plugin relays `/api/ci/*`
/// here once LosOS Login or the spare key let the caller in, and says who
/// they are ([`losos_ci_core::page::Asker`]).
pub(super) struct Page;

impl Page {
    pub(super) fn routes(cfg: &mut web::ServiceConfig) {
        cfg.route("/ci", web::get().to(Page::overview))
            .route("/ci/runner", web::put().to(Page::set_lend))
            .route("/ci/runs", web::get().to(Page::runs))
            .route("/ci/runs/{id}", web::get().to(Page::run))
            .route("/ci/runs/{id}/cancel", web::post().to(Page::cancel))
            .route("/ci/runs/{id}/rerun", web::post().to(Page::rerun))
            .route(
                "/ci/runs/{id}/artifacts/{name}",
                web::get().to(artifacts::Artifacts::download),
            )
            .route("/ci/jobs/{id}/log", web::get().to(Page::log))
            .route("/ci/workflows", web::get().to(Page::workflows))
            .route("/ci/dispatch", web::post().to(Page::dispatch))
            .route("/ci/desktop/claim", web::post().to(desktop::Desktop::claim))
            .route(
                "/ci/desktop/report",
                web::post().to(desktop::Desktop::report),
            );
    }
}
