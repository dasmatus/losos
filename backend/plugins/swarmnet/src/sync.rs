//! One pass over the box's daemons.

use crate::account::Account;
use crate::balancer::Balancer;
use crate::engine::Engine;
use crate::key::Key;
use crate::network::Network;
use crate::peers::Peers;
use crate::store::Store;
use losos_plugin::{exec, Cache, Config, Log};
use serde_json::{json, Value};
use std::net::{IpAddr, Ipv6Addr, SocketAddr};

/// The pass.
pub struct Sync;

impl Sync {
    /// Bring every daemon's rules and peers in step with its Swarm. A daemon
    /// that does not answer keeps what it has.
    pub fn all() {
        for account in Account::all() {
            let Ok(networks) = Engine(account).networks() else {
                continue;
            };
            let store = Store::of(account);
            let rules: Vec<(String, String)> = networks
                .iter()
                .map(|network| (network.sandbox(), Balancer(network).render()))
                .collect();
            store.write_balancers(&rules);
            if let Some(wanted) = store.wanted() {
                Self::meet(&store, &wanted, &Self::boxes(&networks));
            }
        }
    }

    /// Where the Swarm's boxes are on the LAN.
    fn boxes(networks: &[Network]) -> Vec<IpAddr> {
        let mut boxes: Vec<IpAddr> = networks
            .iter()
            .flat_map(|network| network.boxes.iter().copied())
            .collect();
        boxes.sort_unstable();
        boxes.dedup();
        boxes
    }

    /// Fetch the keys of the boxes that have none here yet. A box that gave
    /// no fitting key is asked again after a quarter of a minute.
    fn meet(store: &Store, wanted: &[Ipv6Addr], boxes: &[IpAddr]) {
        let mut peers = store.peers().kept(wanted, boxes);
        for &address in boxes {
            if peers.missing(wanted).is_empty() {
                break;
            }
            let asked = format!("asked:{address}");
            let known = peers.0.iter().any(|peer| peer.endpoint.ip() == address);
            if known || Cache::get(&asked).is_some() {
                continue;
            }
            let endpoint = SocketAddr::new(address, Self::port());
            let fits = Self::fetch(endpoint).is_some_and(|key| peers.admit(key, endpoint, wanted));
            if fits {
                Log::info(&format!("the encrypted data path reaches {address}"));
            } else {
                Cache::set(&asked, b"1", 15);
            }
        }
        store.write_peers(&peers);
    }

    fn port() -> u16 {
        Config::get_or("port", "4790").parse().unwrap_or(4790)
    }

    /// The key the box at `endpoint` shows (`modules/docker/swarm-link.nix`).
    fn fetch(endpoint: SocketAddr) -> Option<Key> {
        let out = exec::Command::new("curl")
            .args([
                "-fsS",
                "--noproxy",
                "*",
                "--connect-timeout",
                "3",
                "--max-time",
                "10",
                "--max-filesize",
                "100",
            ])
            .arg(format!("http://{endpoint}/key"))
            .timeout_ms(12_000)
            .output()
            .ok()?;
        out.success().then(|| Key::parse(&out.stdout_string()))?
    }

    /// `GET /api/swarm/net`: each daemon's overlay networks with the tasks
    /// behind every service, the boxes reached and the ones still waited for.
    #[must_use]
    pub fn report() -> Value {
        let daemons: Vec<Value> = Account::all()
            .into_iter()
            .filter_map(|account| {
                let networks = Engine(account).networks().ok()?;
                let store = Store::of(account);
                let wanted = store.wanted();
                let peers = store.peers();
                Some(json!({
                    "account": account.name(),
                    "networks": networks.iter().map(Self::network).collect::<Vec<_>>(),
                    "address": wanted.as_ref().and(store.own()),
                    "boxes": Self::reached(&peers),
                    "waiting": peers.missing(&wanted.unwrap_or_default()),
                }))
            })
            .collect();
        json!({ "daemons": daemons })
    }

    fn reached(peers: &Peers) -> Vec<Value> {
        let line =
            |peer: &crate::Peer| json!({ "address": peer.key.address(), "at": peer.endpoint.ip() });
        peers.0.iter().map(line).collect()
    }

    fn network(network: &Network) -> Value {
        let services: Vec<Value> = network
            .services
            .iter()
            .map(|service| {
                json!({ "name": service.name, "address": service.vip, "tasks": service.tasks })
            })
            .collect();
        json!({ "name": network.name, "ingress": network.ingress, "services": services })
    }
}
