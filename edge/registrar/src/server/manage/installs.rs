//! New PCs that boot from the network. The edge broadcasts a DISCOVER, each
//! box answers it with an image and its settings, and the edge hands both to
//! a PC with empty disks, or one an admin accepted. What a PC is told is decided in
//! `losos_gateway_core::installs`; this keeps the file, the marker that runs
//! the PXE responder, and the sockets.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use axum::http::StatusCode;
use axum::response::Response;
use losos_gateway_core::installs::{Discover, Networks, Offers, Pcs};
use miette::{Context, IntoDiagnostic, Result};
use serde_json::{json, Value};
use tokio::net::UdpSocket;

use super::{off, plain, unauthorized, unix_now, AppState, Manage, Who};
use crate::action::Action;
use crate::fsutil;
use crate::opts::ManageOpts;

mod answers;
mod boot;
mod leases;
mod page;
pub(super) use boot::Netboot;
use leases::Leases;
pub(super) use page::NewPcs;

/// The PCs, the boxes that offered, and the settings on their way.
pub(super) struct Installs {
    file: PathBuf,
    /// `None` on an edge that installs no PCs.
    marker: Option<PathBuf>,
    /// Where the DISCOVER goes, when not to every network of this edge.
    target: Option<String>,
    pcs: tokio::sync::Mutex<Pcs>,
    offers: Mutex<Offers>,
    leases: Mutex<Leases>,
    /// Sends a DISCOVER now.
    changed: tokio::sync::Notify,
}

impl Installs {
    /// Read the PCs, and put the marker in step with the switch they hold.
    ///
    /// # Errors
    /// The file cannot be read, or is not one this edge wrote.
    pub(super) fn load(opts: &ManageOpts) -> Result<Self> {
        let file = Path::new(opts.key_file()).with_file_name("installs.json");
        let pcs = match std::fs::read(&file) {
            Ok(bytes) => serde_json::from_slice(&bytes)
                .into_diagnostic()
                .wrap_err_with(|| format!("read {}", file.display()))?,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Pcs::default(),
            Err(error) => {
                return Err(error)
                    .into_diagnostic()
                    .wrap_err_with(|| format!("read {}", file.display()))
            }
        };
        let installs = Self {
            file,
            marker: opts.netboot_marker().as_ref().map(PathBuf::from),
            target: opts.netboot_discover().clone(),
            pcs: tokio::sync::Mutex::new(pcs),
            offers: Mutex::default(),
            leases: Mutex::default(),
            changed: tokio::sync::Notify::new(),
        };
        let open = installs.pcs.try_lock().is_ok_and(|pcs| pcs.open());
        installs.mark(open);
        Ok(installs)
    }

    fn offers(&self) -> MutexGuard<'_, Offers> {
        self.offers.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn leases(&self) -> MutexGuard<'_, Leases> {
        self.leases.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The PXE responder runs while the marker is there.
    fn mark(&self, open: bool) {
        let Some(marker) = &self.marker else {
            return;
        };
        let done = if open {
            std::fs::write(marker, "")
        } else {
            std::fs::remove_file(marker)
        };
        match done {
            Err(error) if open || error.kind() != std::io::ErrorKind::NotFound => {
                tracing::error!(target: Action::Serve.target(), "{}: {error}", marker.display());
            }
            _ => {}
        }
    }

    /// Change the PCs: written down first, then in effect.
    async fn change<T>(
        &self,
        change: impl FnOnce(&mut Pcs) -> Result<T, &'static str>,
    ) -> Result<T, Response> {
        let mut pcs = self.pcs.lock().await;
        let mut next = pcs.clone();
        let made = change(&mut next).map_err(|why| plain(StatusCode::BAD_REQUEST, why))?;
        self.write(&next).await?;
        *pcs = next;
        Ok(made)
    }

    async fn write(&self, pcs: &Pcs) -> Result<(), Response> {
        let text = serde_json::to_vec_pretty(pcs).unwrap_or_default();
        let written = fsutil::atomic_write(&self.file, &text, 0o600).await;
        written.map_err(|error| {
            tracing::error!(target: Action::Serve.target(), "{}: {error}", self.file.display());
            plain(
                StatusCode::INTERNAL_SERVER_ERROR,
                "the PCs could not be written down",
            )
        })
    }

    /// What the page shows.
    async fn document(&self) -> Value {
        let pcs = self.pcs.lock().await;
        json!({
            "available": self.marker.is_some(),
            "open": pcs.open(),
            "boxes": self.offers().rows(unix_now()),
            "pcs": pcs.rows(),
        })
    }

    /// Until the next DISCOVER: short while no box has answered.
    fn pause(&self) -> Duration {
        if self.offers().any(unix_now()) {
            Duration::from_mins(5)
        } else {
            Duration::from_secs(10)
        }
    }

    /// Ask the network's boxes for an image, for as long as the registrar
    /// runs and while the switch is on.
    pub(super) async fn discover(&self) {
        if self.marker.is_none() {
            return;
        }
        let mut quiet = false;
        loop {
            if !self.pcs.lock().await.open() {
                self.changed.notified().await;
                continue;
            }
            match self.broadcast().await {
                Ok(()) => quiet = false,
                Err(error) if !quiet => {
                    tracing::warn!(target: Action::Serve.target(), "DISCOVER: {error}");
                    quiet = true;
                }
                Err(_) => {}
            }
            let _ = tokio::time::timeout(self.pause(), self.changed.notified()).await;
        }
    }

    async fn broadcast(&self) -> std::io::Result<()> {
        let socket = UdpSocket::bind("0.0.0.0:0").await?;
        socket.set_broadcast(true)?;
        if let Some(target) = &self.target {
            socket.send_to(Discover::packet(), target).await?;
            return Ok(());
        }
        let table = tokio::fs::read_to_string("/proc/net/route").await?;
        let is_card = |name: &str| {
            Path::new("/sys/class/net")
                .join(name)
                .join("device")
                .exists()
        };
        let mut sent = Ok(());
        for address in Networks::read(&table, is_card).broadcasts() {
            let to = (address, Discover::port());
            // A network that is down does not keep the others from hearing it.
            if let Err(error) = socket.send_to(Discover::packet(), to).await {
                sent = Err(error);
            }
        }
        sent
    }
}
