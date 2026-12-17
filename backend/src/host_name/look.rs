//! Reading the box's own name off the running system, for [`Sighting`].
//!
//! `/etc/hostname` holds the running name, systemd-resolved the one it publishes
//! on the LAN, and `losos-registrar announce` leaves the name an edge
//! refused in a file on `/run` (modules/proxy.nix).

use std::path::PathBuf;

use super::clash::Sighting;

/// The scanner thread's view: one system bus connection kept between scans,
/// and the file the edge's refusals land in.
pub struct Look {
    bus: Option<zbus::blocking::Connection>,
    refused_file: PathBuf,
}

impl Look {
    /// `$LOSOS_HOST_NAME_REFUSED_FILE`, or the path modules/proxy.nix passes.
    pub(crate) fn from_env() -> Self {
        Self {
            bus: None,
            refused_file: PathBuf::from(crate::io_backend::env_or(
                "LOSOS_HOST_NAME_REFUSED_FILE",
                "/run/losos/host-name-refused",
            )),
        }
    }

    /// What the box sees of its name now.
    pub fn sight(&mut self) -> Sighting {
        Sighting {
            running: std::fs::read_to_string("/etc/hostname")
                .map(|h| h.trim().to_string())
                .unwrap_or_default(),
            published: self.published(),
            refused: std::fs::read_to_string(&self.refused_file)
                .ok()
                .map(|r| r.trim().to_string())
                .filter(|r| !r.is_empty()),
        }
    }

    /// The edge's refusal is handled (or was of a name the box no longer
    /// runs): forget it.
    pub fn forget_refusal(&self) {
        let _ = std::fs::remove_file(&self.refused_file);
    }

    /// systemd-resolved's `LLMNRHostname`: the name it answers for on the
    /// LAN. After a conflict it is the host name with a number added. `None`
    /// when resolved is not on the bus.
    fn published(&mut self) -> Option<String> {
        if self.bus.is_none() {
            self.bus = zbus::blocking::Connection::system().ok();
        }
        let bus = self.bus.as_ref()?;
        let read = bus
            .call_method(
                Some("org.freedesktop.resolve1"),
                "/org/freedesktop/resolve1",
                Some("org.freedesktop.DBus.Properties"),
                "Get",
                &("org.freedesktop.resolve1.Manager", "LLMNRHostname"),
            )
            .and_then(|reply| reply.body().deserialize::<zbus::zvariant::OwnedValue>())
            .and_then(|value| String::try_from(value).map_err(zbus::Error::from));
        match read {
            Ok(name) => Some(name),
            Err(e) => {
                tracing::debug!(error = %e, "systemd-resolved did not say which name it publishes");
                self.bus = None;
                None
            }
        }
    }
}
