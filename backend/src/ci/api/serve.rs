//! Binding the three sockets, with the dispatcher ticking beside them.

use super::events::Events;
use super::runner::Runner;
use super::{Page, Shared};
use crate::ci::dispatch::Ci;
use actix_web::dev::Server;
use actix_web::{web, App, HttpServer};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

/// Where `serve` listens. The sockets' directories say who gets to them
/// (modules/ci.nix).
pub struct Sockets {
    events: PathBuf,
    runner: PathBuf,
    page: PathBuf,
}

/// The largest body a socket takes, in bytes.
#[derive(Clone, Copy)]
enum Body {
    Request = 64 * 1024,
    /// An artifact: 24 MiB in base64.
    Artifact = 34 * 1024 * 1024,
}

impl Sockets {
    #[must_use]
    pub fn new(events: PathBuf, runner: PathBuf, page: PathBuf) -> Self {
        Self {
            events,
            runner,
            page,
        }
    }

    /// # Errors
    /// When a socket cannot be bound or the server stops.
    pub fn serve(self, ci: Arc<Ci>) -> anyhow::Result<()> {
        ci.recover()?;
        let ticking = ci.clone();
        std::thread::spawn(move || Self::tick(&ticking));
        let data = web::Data::new(ci);
        actix_web::rt::System::new().block_on(async move {
            let servers = [
                Self::listen(&data, &self.events, 0o666, Events::routes, Body::Request)?,
                Self::listen(&data, &self.runner, 0o666, Runner::routes, Body::Artifact)?,
                Self::listen(&data, &self.page, 0o600, Page::routes, Body::Request)?,
            ];
            for result in futures_util::future::join_all(servers).await {
                result?;
            }
            Ok(())
        })
    }

    /// Follows the jobs every two seconds, and sweeps once an hour.
    fn tick(ci: &Ci) {
        let mut ticks = 0u32;
        loop {
            if let Err(error) = ci.tick() {
                tracing::warn!(target: "ci", "tick: {error:#}");
            }
            ticks = ticks.wrapping_add(1);
            if ticks.is_multiple_of(1800) {
                let _ = ci.sweep();
            }
            std::thread::sleep(Duration::from_secs(2));
        }
    }

    fn listen(
        data: &Shared,
        path: &Path,
        mode: u32,
        routes: fn(&mut web::ServiceConfig),
        body: Body,
    ) -> anyhow::Result<Server> {
        let _ = std::fs::remove_file(path);
        let data = data.clone();
        let server = HttpServer::new(move || {
            App::new()
                .app_data(data.clone())
                .app_data(web::JsonConfig::default().limit(body as usize))
                .configure(routes)
        });
        let server = server.workers(2).bind_uds(path)?;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode))?;
        tracing::info!(socket = %path.display(), "listening");
        Ok(server.run())
    }
}
