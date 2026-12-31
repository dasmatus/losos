//! The box's side of an install: the ports an app may get, the box's own app
//! names it may not take, and the record it starts with.

use super::{AppKind, ComposeRequest, Conflict, Phase, Record, RunAs, ShapeCtx};
use alloc::{format, string::String, vec::Vec};

/// The lowest port an app may listen on.
pub(super) enum LowestPort {
    /// The lowest port an unprivileged process can bind. Every app runs
    /// without root and without capabilities, so an app that listens below
    /// this cannot start, and it is better told so than left crash-looping.
    Unprivileged,
}

impl LowestPort {
    pub(super) fn number(&self) -> u16 {
        match self {
            Self::Unprivileged => 1024,
        }
    }
}

/// What lososd needs to know about this box to offer installs at all.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(set(builtin), build)]
pub struct Config {
    /// The range Traefik forwards from, inclusive.
    ports: (u16, u16),
    /// Names the box's own apps already have (`losos.apps.builtin`).
    builtin: Vec<String>,
    /// Ports the box keeps for itself (`$LOSOS_APPS_RESERVED_PORTS`).
    reserved: Vec<u16>,
    /// Ports the box's own apps listen on (`$LOSOS_APPS_TAKEN_PORTS`).
    taken: Vec<(u16, String)>,
}

impl Config {
    /// Read `$LOSOS_APPS_PORTS` (`30000-30099`).
    #[must_use]
    pub fn parse_port_range(raw: &str) -> Option<(u16, u16)> {
        let (first, last) = raw.trim().split_once('-')?;
        let (first, last) = (first.parse().ok()?, last.parse().ok()?);
        (first <= last && first >= LowestPort::Unprivileged.number()).then_some((first, last))
    }

    /// What the start of the app `release` holds its Compose file to, beside
    /// the other apps and `services`, the Store's by port and name.
    #[must_use]
    pub fn shaping(
        &self,
        release: &str,
        run_as: RunAs,
        records: &[Record],
        services: Vec<(u16, String)>,
    ) -> ShapeCtx {
        let apps = records
            .iter()
            .filter(|other| other.release() != release)
            .filter_map(|other| Some((other.app_port()?, other.release().clone())));
        let mut taken: Vec<(u16, String)> = apps.collect();
        taken.extend(services);
        taken.extend(self.taken.iter().cloned());
        ShapeCtx::build()
            .release(release.into())
            .run_as(run_as)
            .reserved(self.reserved.clone())
            .taken(taken)
            .service(None)
            .done()
    }

    /// The ports opened on the LAN for apps and services, inclusive.
    #[must_use]
    pub fn open_ports(&self) -> (u16, u16) {
        self.ports
    }

    /// Refuse a new app the name of one of the box's own.
    ///
    /// # Errors
    /// The conflict, with the name in it.
    pub fn check_name(&self, release: &str) -> Result<(), Conflict> {
        if self.is_builtin(release) {
            return Err(Conflict::new(format!(
                "{release} is the name of one of the box's own apps. Choose a different name."
            )));
        }
        Ok(())
    }

    /// Refuse to take one of the box's own apps off it.
    ///
    /// # Errors
    /// The conflict, with the name in it.
    pub fn check_removable(&self, release: &str) -> Result<(), Conflict> {
        if self.is_builtin(release) {
            return Err(Conflict::new(format!(
                "{release} is one of the box's own apps and stays."
            )));
        }
        Ok(())
    }

    fn is_builtin(&self, release: &str) -> bool {
        self.builtin.iter().any(|own| own == release)
    }

    /// The record of the app `request` asks for, whose install starts at `now`.
    /// An app that is there keeps its ports; a new one gets none of `held`.
    ///
    /// # Errors
    /// No port is left for another app.
    pub fn installing(
        &self,
        request: &ComposeRequest,
        records: &[Record],
        held: &[u16],
        now: u64,
    ) -> Result<Record, Conflict> {
        let Some(front_port) = self.allocate_port(records, held, request.release()) else {
            return Err(Conflict::new(
                "This box has no room for another app. Remove one first.".into(),
            ));
        };
        Ok(Record::build()
            .release(request.release().clone())
            .kind(AppKind::Compose)
            .title(request.title().clone())
            .run_as(RunAs::Notshared)
            .front_port(front_port)
            .app_port(Record::of(records, request.release()).and_then(Record::app_port))
            .phase(Phase::Installing)
            .message(None)
            .updated_at(now)
            .done())
    }

    /// The front port for `release`: the one it already has, else the lowest
    /// the other apps leave free. `None` when the range is used up.
    fn allocate_port(&self, records: &[Record], held: &[u16], release: &str) -> Option<u16> {
        if let Some(own) = Record::of(records, release) {
            return Some(own.front_port());
        }
        (self.ports.0..=self.ports.1).find(|port| {
            !held.contains(port) && records.iter().all(|other| other.front_port() != *port)
        })
    }
}

#[cfg(test)]
mod tests;
