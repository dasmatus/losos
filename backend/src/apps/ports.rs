//! The ports an app may get, and the box's own app names it may not take.

use super::model::{conflict, Record, RunAs, FIRST_UNPRIVILEGED_PORT};
/// What lososd needs to know about this box to offer installs at all.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    /// The range Traefik forwards from, inclusive.
    pub ports: (u16, u16),
    /// Names the box's own apps already have (`losos.apps.builtin`).
    pub builtin: Vec<String>,
}

impl Config {
    pub(crate) fn check_name(&self, release: &str) -> anyhow::Result<()> {
        if self.builtin.iter().any(|b| b == release) {
            return conflict(format!(
                "{release} is the name of one of the box's own apps. Choose a different name."
            ));
        }
        Ok(())
    }
}

/// Read `$LOSOS_APPS_PORTS` (`30000-30099`).
pub(crate) fn parse_port_range(raw: &str) -> Option<(u16, u16)> {
    let (a, b) = raw.trim().split_once('-')?;
    let (a, b) = (a.parse().ok()?, b.parse().ok()?);
    (a <= b && a >= FIRST_UNPRIVILEGED_PORT).then_some((a, b))
}

/// The front port for `release`: the one it already has, else the lowest the
/// other apps leave free. `None` when the range is used up.
pub(crate) fn allocate_port(range: (u16, u16), records: &[Record], release: &str) -> Option<u16> {
    if let Some(own) = records.iter().find(|r| r.release == release) {
        return Some(own.front_port);
    }
    (range.0..=range.1).find(|p| records.iter().all(|r| r.front_port != *p))
}

// ── Shaping an app's Compose file ─────────────────────────────────────────

/// What [`crate::compose`] needs to know about the install it is shaping.
#[derive(Debug, Clone)]
pub struct ShapeCtx {
    pub release: String,
    pub run_as: RunAs,
    /// Ports the box keeps for itself (`$LOSOS_APPS_RESERVED_PORTS`).
    pub reserved: Vec<u16>,
    /// Ports other apps already listen on, with the app's name.
    pub taken: Vec<(u16, String)>,
    /// The LAN port the app is reached on (`frontPort` in its record), which
    /// Traefik on the box holds. None for the box's own apps, which nginx
    /// serves on a path of the front door instead.
    pub front_port: Option<u16>,
}

/// An app this box will not run, and why, in a sentence for the owner.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct Refusal(pub String);

pub(crate) fn refuse<T>(message: impl Into<String>) -> Result<T, Refusal> {
    Err(Refusal(message.into()))
}

/// Refuse a port below 1024, one the box keeps, or one another app holds.
pub(crate) fn check_port(port: u16, ctx: &ShapeCtx) -> Result<(), Refusal> {
    if port < FIRST_UNPRIVILEGED_PORT {
        return refuse(format!(
            "This app listens on port {port}. Apps here run without root and can only use \
             ports from {FIRST_UNPRIVILEGED_PORT} up; look for a port setting in its properties."
        ));
    }
    if ctx.reserved.contains(&port) {
        return refuse(format!(
            "This app listens on port {port}, which the box keeps for itself. \
             Look for a port setting in its properties."
        ));
    }
    if let Some((_, other)) = ctx
        .taken
        .iter()
        .find(|(p, other)| *p == port && *other != ctx.release)
    {
        return refuse(format!(
            "This app listens on port {port}, which the app {other} already uses. \
             Look for a port setting in its properties."
        ));
    }
    Ok(())
}
