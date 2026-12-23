//! One overlay network as Docker's verbose inspect describes it.

use serde_json::Value;
use std::net::{IpAddr, Ipv4Addr};

/// A service with a virtual IP on a network, and the tasks behind it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Service {
    pub name: String,
    pub vip: Ipv4Addr,
    /// The firewall mark Docker puts on the service's published ports.
    pub mark: u32,
    /// Its tasks' addresses on the network, sorted.
    pub tasks: Vec<Ipv4Addr>,
}

impl Service {
    fn parse(name: &str, seen: &Value) -> Option<Self> {
        let mut tasks: Vec<Ipv4Addr> = seen["Tasks"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|task| Network::address(&task["EndpointIP"]))
            .collect();
        tasks.sort_unstable();
        tasks.dedup();
        Some(Self {
            name: name.to_string(),
            vip: Network::address(&seen["VIP"])?,
            mark: u32::try_from(seen["LocalLBIndex"].as_u64()?).ok()?,
            tasks,
        })
    }
}

/// An overlay network this daemon takes part in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Network {
    pub id: String,
    pub name: String,
    pub ingress: bool,
    /// The LAN addresses of the boxes on it, this one's too.
    pub boxes: Vec<IpAddr>,
    pub services: Vec<Service>,
}

impl Network {
    /// Read `GET /networks/<id>?verbose=true`.
    #[must_use]
    pub fn parse(seen: &Value) -> Option<Self> {
        let id = seen["Id"].as_str().filter(|id| Self::is_id(id))?;
        let mut services: Vec<Service> = seen["Services"]
            .as_object()
            .into_iter()
            .flatten()
            .filter_map(|(name, service)| Service::parse(name, service))
            .collect();
        services.sort_by(|one, two| one.name.cmp(&two.name));
        Some(Self {
            id: id.to_string(),
            name: seen["Name"].as_str().unwrap_or_default().to_string(),
            ingress: seen["Ingress"].as_bool() == Some(true),
            boxes: seen["Peers"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|peer| peer["IP"].as_str()?.parse().ok())
                .collect(),
            services,
        })
    }

    /// The network namespace Docker balances this network's services in.
    #[must_use]
    pub fn sandbox(&self) -> String {
        if self.ingress {
            "ingress_sbox".to_string()
        } else {
            format!("lb_{}", self.id.get(..9).unwrap_or(&self.id))
        }
    }

    /// Whether `id` is one of Docker's: it becomes part of a file name.
    #[must_use]
    pub fn is_id(id: &str) -> bool {
        id.len() >= 9 && id.bytes().all(|byte| byte.is_ascii_alphanumeric())
    }

    /// An address, without the prefix length Docker sometimes leaves on it.
    fn address(value: &Value) -> Option<Ipv4Addr> {
        value.as_str()?.split('/').next()?.parse().ok()
    }
}

#[cfg(test)]
#[path = "network_tests.rs"]
mod tests;
