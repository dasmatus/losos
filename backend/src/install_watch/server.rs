//! Read-only HTTP and SSE for the browser install progress page.

mod assets;
mod events;

use crate::install_watch::state::WatchState;
use actix_web::http::header;
use actix_web::{web, App, HttpResponse, HttpServer};
use anyhow::Context;
use std::future::ready;
use std::net::{SocketAddr, TcpListener};
use std::path::PathBuf;
use std::sync::Arc;

pub(super) struct AppState {
    pub(super) state: Arc<WatchState>,
    pub(super) ui_dir: Option<PathBuf>,
}

/// A running watcher HTTP server, stopped cleanly when dropped.
pub struct ServerHandle {
    addr: SocketAddr,
    stop: Option<tokio::sync::oneshot::Sender<()>>,
    join: Option<std::thread::JoinHandle<()>>,
}

impl ServerHandle {
    #[must_use]
    pub fn addr(&self) -> SocketAddr {
        self.addr
    }

    /// Bind `bind`, then serve the watcher on a background thread.
    ///
    /// # Errors
    /// When the address cannot be bound or the server thread cannot start.
    pub fn start_server(
        bind: SocketAddr,
        state: Arc<WatchState>,
        ui_dir: Option<PathBuf>,
    ) -> anyhow::Result<ServerHandle> {
        let listener = TcpListener::bind(bind).with_context(|| format!("binding {bind}"))?;
        listener
            .set_nonblocking(true)
            .context("making the install watch listener nonblocking")?;
        let addr = listener.local_addr().context("reading the bound address")?;
        let (stop, shutdown) = tokio::sync::oneshot::channel();
        let join = std::thread::Builder::new()
            .name("install-watch-http".to_owned())
            .spawn(move || Self::serve(listener, state, ui_dir, shutdown))
            .context("starting the install watch server thread")?;
        Ok(ServerHandle {
            addr,
            stop: Some(stop),
            join: Some(join),
        })
    }

    fn serve(
        listener: TcpListener,
        state: Arc<WatchState>,
        ui_dir: Option<PathBuf>,
        shutdown: tokio::sync::oneshot::Receiver<()>,
    ) {
        actix_web::rt::System::new().block_on(async move {
            let data = web::Data::new(AppState { state, ui_dir });
            let Ok(server) = HttpServer::new(move || {
                App::new()
                    .app_data(data.clone())
                    .route("/api/install/status", web::get().to(AppState::status))
                    .route("/api/install/events", web::get().to(events::Events::events))
                    .route("/", web::get().to(assets::Assets::index))
                    .route("/install", web::get().to(assets::Assets::index))
                    .route("/install/", web::get().to(assets::Assets::index))
                    .route("/{path:.*}", web::get().to(assets::Assets::static_file))
            })
            .workers(1)
            .disable_signals()
            .shutdown_timeout(1)
            .listen(listener) else {
                return;
            };
            let server = server.run();
            let handle = server.handle();
            actix_web::rt::spawn(async move {
                let _ = shutdown.await;
                handle.stop(true).await;
            });
            let _ = server.await;
        });
    }
}

impl Drop for ServerHandle {
    fn drop(&mut self) {
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(());
        }
        if let Some(join) = self.join.take() {
            let _ = join.join();
        }
    }
}

impl AppState {
    async fn status(data: web::Data<AppState>) -> HttpResponse {
        ready(()).await;
        HttpResponse::Ok()
            .insert_header((header::CACHE_CONTROL, "no-store"))
            .json(data.state.snapshot())
    }
}
