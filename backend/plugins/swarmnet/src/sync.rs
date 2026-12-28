//! One pass over the box's daemons.

use crate::account::Account;
use crate::engine::Engine;
use crate::key::Key;
use crate::network::Network;
use crate::peers::Peers;
use crate::shown::Shown;
use crate::store::Store;
use crate::turn::Turn;
use alloc::string::{String, ToString};
use alloc::{format, vec::Vec};
use core::net::{IpAddr, Ipv6Addr, SocketAddr};
use losos_plugin::{exec, Cache, Log};
use serde_json::{json, Value};

/// The pass.
pub struct Sync;

impl Sync {
    /// Bring the data path's peers in step with the Swarm of the daemon that
    /// has it. A daemon that does not answer keeps the peers it has.
    pub fn all() {
        for account in Account::all() {
            let store = Store::of(account);
            let Some(wanted) = store.wanted() else {
                continue;
            };
            if let Ok(networks) = Engine::new(account).networks() {
                Self::meet(&store, &wanted, &Self::boxes(&networks));
            }
        }
    }

    /// Where the Swarm's boxes are on the LAN.
    fn boxes(networks: &[Network]) -> Vec<IpAddr> {
        let mut boxes: Vec<IpAddr> = networks
            .iter()
            .flat_map(|network| network.boxes().iter().copied())
            .collect();
        boxes.sort_unstable();
        boxes.dedup();
        boxes
    }

    /// Fetch the keys of the boxes that have none here yet, each written as
    /// it comes. The first box without a fitting key ends the pass, so slow
    /// ones never fill the plugin's time, and the next one starts after it.
    fn meet(store: &Store, wanted: &[Ipv6Addr], boxes: &[IpAddr]) {
        let own = store.own();
        let mut peers = store.peers().kept(wanted, boxes);
        store.write_peers(&peers);
        for &address in Turn::after(Self::failed(), boxes).hosts() {
            if peers.missing(wanted).is_empty() {
                break;
            }
            let asked = format!("asked:{address}");
            let known = peers
                .list()
                .iter()
                .any(|peer| peer.endpoint().ip() == address);
            if known || Cache::get(&asked).is_some() {
                continue;
            }
            let endpoint = SocketAddr::new(address, Self::port());
            let key = Self::fetch(endpoint);
            match Shown::take(key, endpoint, own, wanted, &mut peers) {
                Shown::Own => {
                    Cache::set(&asked, b"1", 300);
                    continue;
                }
                Shown::Nothing => {
                    Cache::set(&asked, b"1", 15);
                    Cache::set("failed", address.to_string().as_bytes(), 3_600);
                    break;
                }
                Shown::Peer => {}
            }
            store.write_peers(&peers);
            Log::info(&format!("the encrypted data path reaches {address}"));
        }
    }

    /// The box that ended the last pass that failed.
    fn failed() -> Option<IpAddr> {
        String::from_utf8(Cache::get("failed")?).ok()?.parse().ok()
    }

    /// Where every box shows its key (`modules/docker/swarm-link.nix`).
    fn port() -> u16 {
        4790
    }

    /// The key the box at `endpoint` shows. A box that is still starting can
    /// take over ten seconds to answer.
    fn fetch(endpoint: SocketAddr) -> Option<Key> {
        let out = exec::Command::new("curl")
            .args([
                "-fsS",
                "--noproxy",
                "*",
                "--connect-timeout",
                "5",
                "--max-time",
                "15",
                "--max-filesize",
                "100",
            ])
            .arg(format!("http://{endpoint}/key"))
            .timeout_ms(16_000)
            .output()
            .ok()?;
        out.success().then(|| Key::parse(&out.stdout_string()))?
    }

    /// `GET /api/swarm/net`: each daemon's overlay networks and the boxes
    /// on each, the boxes reached and the ones still waited for.
    #[must_use]
    pub fn report() -> Value {
        let daemons: Vec<Value> = Account::all()
            .into_iter()
            .filter_map(|account| {
                let networks = Engine::new(account).networks().ok()?;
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
        let line = |peer: &crate::Peer| json!({ "address": peer.key().address(), "at": peer.endpoint().ip() });
        peers.list().iter().map(line).collect()
    }

    fn network(network: &Network) -> Value {
        json!({ "name": network.name(), "boxes": network.boxes() })
    }
}
