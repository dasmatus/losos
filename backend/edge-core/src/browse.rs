//! The LAN browse: what resolved's `BrowseServices` replies leave to resolve.
//! A reply of the wrong shape is skipped, never a panic.

use alloc::string::{String, ToString};
use alloc::vec::Vec;
use serde_json::{json, Value};

/// How an edge is found on the LAN.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lan {
    /// The DNS-SD service type an edge advertises.
    ServiceType,
    /// mDNS's domain, the only one an edge advertises on.
    Domain,
    /// systemd-resolved's Varlink socket. Any local user may browse and
    /// resolve on it, so lososd needs no extra privilege for it.
    ResolveSocket,
}

impl Lan {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Lan::ServiceType => "_losos-edge._tcp",
            Lan::Domain => "local",
            Lan::ResolveSocket => "/run/systemd/resolve/io.systemd.Resolve",
        }
    }
}

/// One DNS-SD instance on one link: what `ResolveService` is asked about.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(name, ifindex), build)]
pub struct Instance {
    name: String,
    service_type: String,
    domain: String,
    /// The link it was seen on. Resolving on that link asks the edge there,
    /// which is the address this box can reach it at.
    ifindex: u32,
}

impl Instance {
    /// The parameters of the `ResolveService` call for this instance.
    /// `family` 0 (`AF_UNSPEC`) asks for both address families, and `flags` 0
    /// keeps the TXT and address lookups resolved does by default.
    #[must_use]
    pub fn resolve_parameters(&self) -> Value {
        json!({
            "name": self.name,
            "type": self.service_type,
            "domain": self.domain,
            "ifindex": self.ifindex,
            "family": 0,
            "flags": 0,
        })
    }

    /// One `browserServiceData` entry: the instance, the mDNS family it was
    /// seen over, and whether it was added (or removed).
    fn read(entry: &Value) -> Option<(Self, i64, bool)> {
        let instance = Instance {
            name: entry.get("name")?.as_str()?.to_string(),
            service_type: entry.get("type")?.as_str()?.to_string(),
            domain: entry.get("domain")?.as_str()?.to_string(),
            ifindex: u32::try_from(entry.get("ifindex")?.as_u64()?).ok()?,
        };
        let family = entry.get("family")?.as_i64()?;
        let added = match entry.get("updateFlag")?.as_str()? {
            "added" => true,
            "removed" => false,
            _ => return None,
        };
        Some((instance, family, added))
    }
}

/// The instances present so far, each with the mDNS family it was seen over
/// (resolved runs one mDNS scope per link and family and reports each), in
/// the order they were first seen.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Present {
    seen: Vec<(Instance, i64)>,
}

impl Present {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The parameters of the one `BrowseServices` call a scan makes: every
    /// link (`ifindex` 0) and flags 0, which resolved widens to every protocol
    /// it has, mDNS included (it refuses a browse without mDNS).
    #[must_use]
    pub fn browse_parameters() -> Value {
        json!({
            "domain": Lan::Domain.as_str(),
            "type": Lan::ServiceType.as_str(),
            "ifindex": 0,
            "flags": 0,
        })
    }

    /// Apply one `BrowseServices` reply. An entry with no name (resolved
    /// allows that for a plain SRV service, and an edge always names itself),
    /// of another type, or of any other shape is skipped.
    pub fn apply(&mut self, parameters: &Value) {
        let Some(entries) = parameters
            .get("browserServiceData")
            .and_then(Value::as_array)
        else {
            return;
        };
        for (instance, family, added) in entries.iter().filter_map(Instance::read) {
            if instance.name.is_empty() || instance.service_type != Lan::ServiceType.as_str() {
                continue;
            }
            let key = (instance, family);
            let known = self.seen.iter().position(|entry| *entry == key);
            match (added, known) {
                (true, None) => self.seen.push(key),
                (false, Some(i)) => {
                    self.seen.remove(i);
                }
                _ => {}
            }
        }
    }

    /// The instances to resolve: one per name and link, in the order first
    /// seen. An edge reachable over both families on one link is one lookup,
    /// because `ResolveService` with no family returns both addresses.
    #[must_use]
    pub fn to_resolve(&self) -> Vec<Instance> {
        let mut out: Vec<Instance> = Vec::new();
        for (instance, _) in &self.seen {
            if !out.contains(instance) {
                out.push(instance.clone());
            }
        }
        out
    }
}
