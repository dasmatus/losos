//! The log reader's HTTP side, on the Unix socket only nginx (its group)
//! and root may open: the routes, and what the reader knows at start.
//!
//! The journal, redaction, search and the JSON and text routes are
//! `losos-logs` from losos-project/common; the rules of the sign-in and of
//! the page without JavaScript are `losos_logs_core`'s.

use super::graph::{Api, Graph};
use super::lososd::Lososd;
use actix_web::{web, HttpRequest, HttpResponse, HttpResponseBuilder};
use losos_logs::{Catalogue, Journal, Logs};
use losos_logs_core::Caller;
use losos_page::logs::PATH;
use std::path::PathBuf;
use std::sync::Arc;

mod files;
mod key;
mod page;
mod shape;
mod spare;
#[cfg(test)]
pub(super) mod tests;

use files::Files;
use key::KeyPage;
use page::LogPage;

pub use spare::Spare;

/// Everything the reader knows at start.
pub struct Reader {
    /// The journal, its unit list and the spare key as the sign-in.
    logs: Logs<Spare>,
    lososd: Option<Lososd>,
    /// The built admin page (losos-admin-ui): its catalogue and stylesheet.
    ui_dir: Option<PathBuf>,
    /// The sidebar has Office (`losos.office.folder`).
    office: bool,
    /// The GraphQL API's schema ([`Graph::schema`]).
    graph: Api,
}

impl Reader {
    /// The source the pane shows when a request names none.
    #[must_use]
    pub fn default_unit() -> &'static str {
        "lososd"
    }

    /// lososd's own log alone, for a box with no usable unit list.
    #[must_use]
    pub fn lososd_alone() -> Catalogue {
        Catalogue::single(Self::default_unit(), "lososd.service")
    }

    #[must_use]
    pub fn new(journal: Journal, catalogue: Catalogue, gate: Spare, graph: Api) -> Self {
        Self {
            logs: Logs::new(journal, catalogue, gate, Self::default_unit()),
            lososd: None,
            ui_dir: None,
            office: false,
            graph,
        }
    }

    /// lososd says who is signed in, while it runs.
    #[must_use]
    pub fn asking(self, lososd: Option<Lososd>) -> Self {
        Self { lososd, ..self }
    }

    /// The page without JavaScript takes its text and styles from `ui_dir`.
    #[must_use]
    pub fn drawing(self, ui_dir: Option<PathBuf>, office: bool) -> Self {
        Self {
            ui_dir,
            office,
            ..self
        }
    }

    /// The routes, for an `App`.
    ///
    /// `/api/logs/*` is Settings › Logs; under [`PATH`] is the same pane
    /// for a browser without JavaScript; `/internal/logs/excerpt` is for
    /// lososd's problem reports, and refuses what nginx forwards.
    pub fn routes(cfg: &mut web::ServiceConfig) {
        cfg.route("/api/logs/graphql", web::get().to(Graph::serve))
            .route("/api/logs/graphql", web::post().to(Graph::serve))
            .route("/api/logs/download", web::get().to(Files::download))
            .route(PATH, web::get().to(LogPage::view))
            .route(
                &format!("{PATH}/download"),
                web::get().to(LogPage::download),
            )
            .route(&format!("{PATH}/key"), web::post().to(KeyPage::sign_in))
            .route("/internal/logs/excerpt", web::get().to(Files::excerpt))
            .route("/health", web::get().to(|| async { "ok" }));
    }

    pub(super) fn logs(&self) -> &Logs<Spare> {
        &self.logs
    }

    pub(super) fn graph(&self) -> &Api {
        &self.graph
    }

    fn gate(&self) -> &Spare {
        self.logs.gate()
    }

    fn caller(&self, req: &HttpRequest) -> Caller {
        self.gate().caller(&Self::request_of(req))
    }

    /// `work` over the reader on a blocking thread: journalctl runs there.
    async fn blocking<T: Send + 'static>(
        reader: &web::Data<Self>,
        work: impl FnOnce(&Self) -> T + Send + 'static,
    ) -> Result<T, String> {
        let reader = Arc::clone(reader);
        let done = web::block(move || work(&reader)).await;
        done.map_err(|busy| busy.to_string())
    }

    fn no_store(mut builder: HttpResponseBuilder) -> HttpResponseBuilder {
        use actix_web::http::header;
        builder
            .insert_header((header::CACHE_CONTROL, "no-store"))
            .insert_header((header::X_CONTENT_TYPE_OPTIONS, "nosniff"));
        builder
    }

    fn broken(why: &str) -> HttpResponse {
        Self::no_store(HttpResponse::InternalServerError()).body(format!("{why}\n"))
    }
}
