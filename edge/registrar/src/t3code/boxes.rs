//! The boxes that may run agents: how busy each said it is, where its worker
//! is reached, and which sessions the door has open there. Kept in memory
//! only: after a restart the next heartbeats fill it again.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Instant;

use losos_t3_core::{Candidate, Choice};

use super::status::Share;
use super::worker::Link;
use super::{Secret, T3Opts};
use crate::config::TenantView;

#[derive(Debug)]
struct Load {
    figure: u32,
    since: Instant,
}

#[derive(Debug)]
struct Open {
    number: u64,
    key: String,
    host: String,
}

#[derive(Debug, Default)]
struct Kept {
    loads: BTreeMap<String, Load>,
    links: BTreeMap<String, Link>,
    open: Vec<Open>,
    next: u64,
}

impl Kept {
    fn sessions(&self, id: &str) -> u32 {
        let here = self.open.iter().filter(|one| one.host == id).count();
        u32::try_from(here).unwrap_or(u32::MAX)
    }

    fn candidate(&self, id: &str, now: Instant) -> Candidate {
        let mut candidate = Candidate::new(id);
        if let Some(load) = self.loads.get(id) {
            let age = now.saturating_duration_since(load.since);
            candidate = candidate.load(load.figure, age.as_secs());
        }
        let here = self.open.iter().filter(|one| one.host == id);
        here.fold(candidate, |candidate, one| candidate.session(&*one.key))
    }
}

/// The listed boxes, and what is known of each.
pub(crate) struct Boxes {
    /// Each box's port on this edge, for as long as the edge runs.
    ports: BTreeMap<String, u16>,
    kept: Mutex<Kept>,
}

impl Boxes {
    pub(crate) fn new(opts: &T3Opts) -> Self {
        let ports = opts.boxes().iter().cloned().zip(opts.ports().0..);
        Self {
            ports: ports.collect(),
            kept: Mutex::default(),
        }
    }

    fn kept(&self) -> MutexGuard<'_, Kept> {
        self.kept.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Take one heartbeat's word on the load. A box that could not tell is
    /// one whose load is not known.
    pub(crate) fn note(&self, id: &str, load: Option<u32>, now: Instant) {
        if !self.ports.contains_key(id) {
            return;
        }
        let load = load.map(|figure| Load { figure, since: now });
        let mut kept = self.kept();
        match load {
            Some(load) => kept.loads.insert(id.to_string(), load),
            None => kept.loads.remove(id),
        };
    }

    /// As [`super::T3Code::assign`].
    pub(crate) fn assign(&self, live: &mut [TenantView]) {
        let mut links = BTreeMap::new();
        for tenant in live {
            let Some(port) = self.ports.get(tenant.id()) else {
                continue;
            };
            // Without a token there is no secret, and so no worker to trust.
            let Ok(secret) = Secret::of_token(tenant.token()) else {
                continue;
            };
            let service = format!("{}:t3code", tenant.id());
            tenant.rented_mut().push((service, *port));
            let link = Link::new(*port, secret);
            links.insert(tenant.id().clone(), link);
        }
        self.kept().links = links;
    }

    pub(crate) fn has_links(&self) -> bool {
        !self.kept().links.is_empty()
    }

    /// Whether `id` is one of the boxes configured for T3 Code.
    pub(crate) fn is_listed(&self, id: &str) -> bool {
        self.ports.contains_key(id)
    }

    /// Take a place for a session of `key` on the best box not in `tried`.
    /// Two shims that ask at once each see the other's place.
    pub(crate) fn take(
        self: &Arc<Self>,
        key: &str,
        tried: &[String],
        now: Instant,
    ) -> Option<Place> {
        let mut kept = self.kept();
        let left = kept.links.keys().filter(|id| !tried.contains(id));
        let left: Vec<Candidate> = left.map(|id| kept.candidate(id, now)).collect();
        let host = Choice::of(key, &left).first()?.to_string();
        let link = kept.links.get(&host)?.clone();
        Some(self.open(&mut kept, key, host, link))
    }

    /// Take a place on `host` when it is listed and connected.
    pub(crate) fn take_host(self: &Arc<Self>, host: &str) -> Option<Place> {
        if !self.is_listed(host) {
            return None;
        }
        let mut kept = self.kept();
        let link = kept.links.get(host)?.clone();
        Some(self.open(&mut kept, "", host.to_string(), link))
    }

    fn open(self: &Arc<Self>, kept: &mut Kept, key: &str, host: String, link: Link) -> Place {
        let number = kept.next;
        kept.next += 1;
        kept.open.push(Open {
            number,
            key: key.to_string(),
            host: host.clone(),
        });
        Place {
            boxes: Arc::clone(self),
            number,
            host,
            link,
        }
    }

    /// What box `id` may know about itself; `None` when it is not listed.
    pub(crate) fn share(&self, id: &str, now: Instant) -> Option<Share> {
        self.ports.get(id)?;
        let kept = self.kept();
        Some(Share::new(
            kept.candidate(id, now).fresh(),
            kept.sessions(id),
        ))
    }
}

/// One session's place on a box, given up when dropped.
pub(crate) struct Place {
    boxes: Arc<Boxes>,
    number: u64,
    host: String,
    link: Link,
}

impl Place {
    pub(crate) fn host(&self) -> &str {
        &self.host
    }

    pub(crate) fn link(&self) -> &Link {
        &self.link
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let mut kept = self.boxes.kept();
        kept.open.retain(|one| one.number != self.number);
    }
}
