//! What the box knows about the install whose Compose file it shapes.

use super::{ports::LowestPort, Refusal, RunAs};
use alloc::{format, string::String, vec::Vec};

/// What [`crate::compose`] needs to know about the install it is shaping.
#[derive(Debug, Clone, losos_fields::Fields)]
#[fields(get(release), copy(run_as), build)]
pub struct ShapeCtx {
    release: String,
    run_as: RunAs,
    /// Ports the box keeps for itself (`$LOSOS_APPS_RESERVED_PORTS`).
    reserved: Vec<u16>,
    /// Ports other apps already listen on, with the app's name.
    taken: Vec<(u16, String)>,
}

impl ShapeCtx {
    /// Refuse a port below 1024, one the box keeps, or one another app holds.
    ///
    /// # Errors
    /// The refusal, with the port named.
    pub fn check_port(&self, port: u16) -> Result<(), Refusal> {
        let lowest = LowestPort::Unprivileged.number();
        if port < lowest {
            return Refusal::because(format!(
                "This app listens on port {port}. Apps here run without root and can only use \
                 ports from {lowest} up; look for a port setting in its properties."
            ));
        }
        if self.reserved.contains(&port) {
            return Refusal::because(format!(
                "This app listens on port {port}, which the box keeps for itself. \
                 Look for a port setting in its properties."
            ));
        }
        if let Some((_, other)) = self
            .taken
            .iter()
            .find(|(held, other)| *held == port && *other != self.release)
        {
            return Refusal::because(format!(
                "This app listens on port {port}, which the app {other} already uses. \
                 Look for a port setting in its properties."
            ));
        }
        Ok(())
    }
}
