//! The tenant registry — the runtime state the reconciler derives config from.
//!
//! In-memory `Mutex<HashMap<id, Tenant>>`, persisted to `registry.json` (id → {hostname, port}) so
//! the registrar re-attaches after an edge restart: on startup it loads the file, restores each
//! tenant's port assignment, and sets `last_seen = now` (grace) so a rebooting edge doesn't
//! immediately prune every appliance mid-reconnect. The reconciler then regenerates Traefik +
//! tunnel config *before* the API opens — mirrors lososd's rebuild re-attach.
//!
//! The [`tokio::sync::Mutex`] (not `std`) is deliberate: **the guard is held across the `.await`
//! on the atomic persist**, which is the whole point — it serialises the snapshot and the write
//! into one critical section, so two concurrent registrations cannot both snapshot and then race
//! their `atomic_write`s at the same target (a torn `registry.json` fails [`Registry::load`] on
//! the next boot, and the edge then refuses to start). The atomic write itself (temp + fsync +
//! rename) runs on `spawn_blocking` — rename atomicity is a filesystem concern, not an async one.
//!
//! `registry.json` is operator-adjacent state that survives reboots, so
//! [`Registry::load`] treats it as untrusted: ports outside the configured
//! range, duplicate port claims and empty ids/hostnames are dropped with a
//! warning rather than becoming live tunnel binds. Hostnames are *not*
//! authoritative here at all — the reconciler overrides them from the
//! operator whitelist (`tenants.json`), which is the security boundary.
//!
//! The file carries a second, independent map: the per-node compute windows
//! `/cluster/join` records (see [`crate::window`]). It is *not* folded into
//! the tenant records, and that is deliberate. A tenant record only exists
//! once the box has registered for a master-proxy tunnel, and it is pruned the
//! moment heartbeats stop; a compute window is set once per boot by a oneshot
//! unit that races the announce client and never runs again. Hanging the
//! window off the tenant would mean a join that lost that race — or a box that
//! joins the mesh without wanting a proxy tunnel at all — silently contributed
//! nothing, with the appliance believing it had opted in. Both maps live under
//! the one lock so a single persist covers both and neither can be written
//! from a stale snapshot of the other.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use tokio::sync::Mutex;

use crate::action::Action;
use crate::config::TenantView;
use crate::error::RegistryError;
use crate::fsutil;
use crate::window::{valid_hhmm, ComputeWindow};

/// A live tenant. `last_seen` is a runtime concern of this module only — it is
/// stripped before reaching [`TenantView`] / config generation.
#[derive(Debug, Clone)]
pub struct Tenant {
    pub hostname: String,
    pub tunnel_port: u16,
    pub last_seen: Instant,
    /// The last thing this appliance said about whether it was busy, and when
    /// it said it.
    ///
    /// Live state, held beside `last_seen` and never written to
    /// `registry.json`. That is the point: an edge that restarts has no idea
    /// who is idle, and must not act on a bit it read off disk from before the
    /// restart — the box may have been woken up in between. Every appliance
    /// re-asserts on its next heartbeat, which is at most `heartbeat_interval`
    /// away, and until then it counts as busy.
    pub idle: Option<(bool, Instant)>,
    /// The memory this box last said it lends to AI models (`crate::inference`),
    /// in MiB, and when. Live state like `idle`: an edge that restarts counts
    /// nobody as lending until they say so again.
    pub llm: Option<(u64, Instant)>,
    /// The spoke that relayed this tenant (`crate::relay`), or `None` for a
    /// box that registered here itself. A relayed tenant's key is
    /// `<spoke>.<box>`; its hostname authority is the spoke's `relay_zone`
    /// rather than a whitelist row, and it is kept alive by the spoke's
    /// `/relay` calls rather than its own heartbeats.
    pub via: Option<String>,
    /// Which of the spoke's gateways relays it (`crate::relay::RelayReq::gateway`).
    /// Live state, not written to `registry.json`: after a restart every
    /// gateway's next `/relay` claims its boxes again, and an entry nobody
    /// claims expires with the heartbeat TTL.
    pub gateway: Option<String>,
    /// The names this box ends TLS for itself, from its last heartbeat
    /// (`crate::passthrough`), or `None` for a box that leaves TLS to the
    /// edge. Written to `registry.json`, unlike `idle`: an edge that
    /// restarted and forgot it would route the box's names with a
    /// certificate of its own until the next heartbeat, which is exactly
    /// what the box asked it never to hold.
    pub tls: Option<Vec<String>>,
}

#[derive(serde::Serialize, serde::Deserialize, Default)]
struct RegistryFile {
    tenants: HashMap<String, RegistryFileTenant>,
    /// `#[serde(default)]` so a `registry.json` written before the mesh
    /// existed still loads. An edge that has never seen a join simply has no
    /// windows, which is exactly what the empty map means.
    #[serde(default)]
    compute_windows: BTreeMap<String, ComputeWindow>,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct RegistryFileTenant {
    hostname: String,
    port: u16,
    /// `#[serde(default)]` so a `registry.json` written before federation
    /// existed still loads; absent means a direct tenant.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    via: Option<String>,
    /// `#[serde(default)]` so a `registry.json` written before passthrough
    /// still loads; absent means the edge ends the box's TLS.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    tls: Option<Vec<String>>,
}

/// The wire form of [`Registry::export`] / [`Registry::import`]. Ages, not
/// instants, and no secrets — see `export` for why.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Snapshot {
    /// Keyed by appliance id. `BTreeMap` so the serialised form is stable and
    /// a store can compare two snapshots bytewise.
    #[serde(default)]
    pub tenants: BTreeMap<String, SnapshotTenant>,
    #[serde(default)]
    pub compute_windows: BTreeMap<String, ComputeWindow>,
}

/// One tenant in a [`Snapshot`].
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SnapshotTenant {
    pub hostname: String,
    #[serde(alias = "rathole_port")]
    pub tunnel_port: u16,
    /// Seconds between the last register/heartbeat and the export.
    pub seen_ago_secs: u64,
    /// The last idle report, as `(idle, seconds between the report and the
    /// export)`. `None` when the box has not reported since it registered.
    #[serde(default)]
    pub idle: Option<(bool, u64)>,
    /// The relaying spoke, for a tenant that reached this edge through one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub via: Option<String>,
}

/// What `/relay` tells the spoke about each box it listed.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Relayed {
    pub id: String,
    pub hostname: String,
    #[serde(alias = "rathole_port")]
    pub tunnel_port: u16,
}

/// A relayed tenant as the reconciler sees it: who relayed it, and the
/// registry key it lives under.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RelayedView {
    /// The registry key, `<spoke>.<box>`.
    pub key: String,
    pub via: String,
    pub hostname: String,
    pub tunnel_port: u16,
    /// What the box said through its spoke about ending TLS itself.
    pub tls: Option<Vec<String>>,
}

/// Everything the registry mutates, under one lock. Two `Mutex`es would need a
/// documented acquisition order to persist both maps into one file without
/// deadlocking; one struct makes the question unaskable.
#[derive(Debug, Default)]
struct State {
    tenants: HashMap<String, Tenant>,
    /// Keyed by node name. `/cluster/join` refuses a node name that is not the
    /// caller's own appliance id, so this is also keyed by appliance id — and
    /// that is what lets the reconciler check a window against the tenant
    /// whitelist.
    windows: BTreeMap<String, ComputeWindow>,
}

#[derive(Debug)]
pub struct Registry {
    inner: Mutex<State>,
    port_range: (u16, u16),
    path: PathBuf,
}

impl Registry {
    /// A new, empty registry backed by `path`. Call [`Registry::load`] before
    /// the API opens to re-attach to any persisted tenants.
    pub fn new(path: impl Into<PathBuf>, port_range: (u16, u16)) -> Self {
        Self {
            inner: Mutex::new(State::default()),
            port_range,
            path: path.into(),
        }
    }

    /// Load persisted tenants and restore their port assignments. Call before
    /// the API opens so existing routes are re-provisioned without waiting for
    /// heartbeats.
    ///
    /// Entries are validated, not trusted: an empty id or hostname, a port
    /// outside the configured range, or a port already claimed by a
    /// lower-sorting id is dropped with a warning. Iterating in id order makes
    /// which duplicate survives deterministic instead of `HashMap`-order
    /// roulette. Compute windows get the same treatment: a bound that is not
    /// `HH:MM` is dropped rather than restored, because the edge's taint timer
    /// interpolates these strings into a `docker node update` invocation and the file is
    /// reachable by anything that can write the state directory.
    /// # Errors
    /// When the state file exists but cannot be read or parsed.
    pub async fn load(&self) -> Result<(), RegistryError> {
        let file = match tokio::fs::read(&self.path).await {
            Ok(b) => b,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(RegistryError::Io(e)),
        };
        let file: RegistryFile = serde_json::from_slice(&file)?;
        let (lo, hi) = self.port_range;
        let now = Instant::now();
        let mut st = self.inner.lock().await;
        let mut claimed: HashSet<u16> = st.tenants.values().map(|t| t.tunnel_port).collect();
        // BTreeMap: deterministic id order, so duplicate resolution is stable.
        for (id, t) in file.tenants.into_iter().collect::<BTreeMap<_, _>>() {
            if id.trim().is_empty() || t.hostname.trim().is_empty() {
                tracing::warn!(
                    target: Action::LoadRegistry.target(),
                    "dropping registry entry with empty id or hostname",
                );
                continue;
            }
            if t.port < lo || t.port > hi {
                tracing::warn!(
                    target: Action::LoadRegistry.target(),
                    "dropping tenant {id}: port {} outside range {lo}-{hi}",
                    t.port,
                );
                continue;
            }
            if !claimed.insert(t.port) {
                tracing::warn!(
                    target: Action::LoadRegistry.target(),
                    "dropping tenant {id}: port {} already claimed",
                    t.port,
                );
                continue;
            }
            st.tenants.insert(
                id,
                Tenant {
                    hostname: t.hostname,
                    tunnel_port: t.port,
                    last_seen: now,
                    idle: None,
                    llm: None,
                    via: t.via,
                    gateway: None,
                    tls: t.tls.map(crate::passthrough::clean),
                },
            );
        }
        for (node, window) in file.compute_windows {
            if node.trim().is_empty() {
                tracing::warn!(
                    target: Action::LoadRegistry.target(),
                    "dropping compute window with an empty node name",
                );
                continue;
            }
            if !valid_hhmm(&window.window_start) || !valid_hhmm(&window.window_end) {
                tracing::warn!(
                    target: Action::LoadRegistry.target(),
                    "dropping compute window for {node}: {:?}-{:?} is not HH:MM",
                    window.window_start,
                    window.window_end,
                );
                continue;
            }
            st.windows.insert(node, window);
        }
        Ok(())
    }

    /// The tenant other than `key` that holds `hostname` now, if any.
    pub async fn holder(&self, hostname: &str, key: &str) -> Option<String> {
        holder_of(&self.inner.lock().await.tenants, hostname, key)
    }

    /// Register (or re-register) a tenant. Allocates a port if new; preserves
    /// the existing port on re-register so Traefik and the tunnel don't churn.
    /// Returns the assigned port.
    ///
    /// # Errors
    /// [`RegistryError::PortRangeExhausted`] if no port is free, or the persist's.
    ///
    /// The lock is held across the persist: concurrent registrations serialise
    /// instead of racing two writes at `registry.json`.
    pub async fn register(&self, id: &str, hostname: &str) -> Result<u16, RegistryError> {
        let mut st = self.inner.lock().await;
        if let Some(holder) = holder_of(&st.tenants, hostname, id) {
            return Err(RegistryError::HostnameTaken {
                hostname: hostname.to_string(),
                holder,
            });
        }
        let port = if let Some(t) = st.tenants.get_mut(id) {
            t.hostname = hostname.to_string();
            t.last_seen = Instant::now();
            t.tunnel_port
        } else {
            let port = alloc_port(&st.tenants, self.port_range)?;
            st.tenants.insert(
                id.to_string(),
                Tenant {
                    hostname: hostname.to_string(),
                    tunnel_port: port,
                    last_seen: Instant::now(),
                    idle: None,
                    llm: None,
                    via: None,
                    gateway: None,
                    tls: None,
                },
            );
            port
        };
        self.persist_locked(&st).await?;
        Ok(port)
    }

    /// Replace the set of tenants `spoke`'s `gateway` relays with `tenants`
    /// (`(box id, hostname)` pairs, already validated by the handler).
    ///
    /// Each listed box is upserted under the key `<spoke>.<id>`: a known key
    /// keeps its port and gets its hostname and `last_seen` refreshed, a new
    /// one is allocated a port. Every key this edge gateway relayed before and did
    /// not list now is removed, while another gateway of the same spoke keeps
    /// its own; a listed key held by another gateway moves to this one, so the hub's picture of a site is always the
    /// spoke's latest list and nothing else — a box that left the site is
    /// gone on the next reconcile, not after the TTL. A key that belongs to
    /// a direct tenant (`via == None`) is never touched: the handler refuses
    /// such an id before it gets here, and this is the second line.
    ///
    /// Returns what was accepted, with the ports, in the order given. The lock
    /// is held across the persist like every other mutation.
    /// # Errors
    /// When the new state cannot be written.
    pub async fn relay(
        &self,
        spoke: &str,
        gateway: Option<&str>,
        tenants: &[(String, String)],
    ) -> Result<Vec<Relayed>, RegistryError> {
        let mut st = self.inner.lock().await;
        let now = Instant::now();
        let listed: HashSet<String> = tenants
            .iter()
            .map(|(id, _)| format!("{spoke}.{id}"))
            .collect();
        // A gateway's list is the whole truth about the boxes *that gateway*
        // relays. Another gateway of the same site keeps its own, and a box
        // that moved here is taken over below rather than dropped.
        st.tenants.retain(|key, t| {
            t.via.as_deref() != Some(spoke)
                || t.gateway.as_deref() != gateway
                || listed.contains(key)
        });
        let mut out = Vec::with_capacity(tenants.len());
        for (id, hostname) in tenants {
            let key = format!("{spoke}.{id}");
            if let Some(holder) = holder_of(&st.tenants, hostname, &key) {
                tracing::warn!(
                    target: Action::Relay.target(),
                    "not relaying {key} as {hostname}: {holder} holds that name",
                );
                continue;
            }
            let port = match st.tenants.get_mut(&key) {
                Some(t) if t.via.as_deref() == Some(spoke) => {
                    t.hostname.clone_from(hostname);
                    t.last_seen = now;
                    if t.gateway.as_deref() != gateway {
                        tracing::info!(
                            target: Action::Relay.target(),
                            "{key} moves from gateway {} to {}",
                            t.gateway.as_deref().unwrap_or("-"),
                            gateway.unwrap_or("-"),
                        );
                        t.gateway = gateway.map(str::to_string);
                    }
                    t.tunnel_port
                }
                Some(_) => continue,
                None => {
                    let port = alloc_port(&st.tenants, self.port_range)?;
                    st.tenants.insert(
                        key,
                        Tenant {
                            hostname: hostname.clone(),
                            tunnel_port: port,
                            last_seen: now,
                            idle: None,
                            llm: None,
                            via: Some(spoke.to_string()),
                            gateway: gateway.map(str::to_string),
                            tls: None,
                        },
                    );
                    port
                }
            };
            out.push(Relayed {
                id: id.clone(),
                hostname: hostname.clone(),
                tunnel_port: port,
            });
        }
        self.persist_locked(&st).await?;
        Ok(out)
    }

    /// The relayed tenants, sorted by key, for the reconciler.
    #[must_use]
    pub async fn relayed(&self) -> Vec<RelayedView> {
        let st = self.inner.lock().await;
        let mut v: Vec<RelayedView> = st
            .tenants
            .iter()
            .filter_map(|(key, t)| {
                t.via.as_ref().map(|via| RelayedView {
                    key: key.clone(),
                    via: via.clone(),
                    hostname: t.hostname.clone(),
                    tunnel_port: t.tunnel_port,
                    tls: t.tls.clone(),
                })
            })
            .collect();
        v.sort_by(|a, b| a.key.cmp(&b.key));
        v
    }

    /// Point a known tenant at `hostname`, persisting the change. Used by the
    /// reconciler to repair a registry entry that disagrees with the operator
    /// whitelist. Returns `false` if the id is unknown or already correct (no
    /// write happens in either case).
    pub(crate) async fn rehost(&self, id: &str, hostname: &str) -> Result<bool, RegistryError> {
        let mut st = self.inner.lock().await;
        match st.tenants.get_mut(id) {
            Some(t) if t.hostname != hostname => t.hostname = hostname.to_string(),
            _ => return Ok(false),
        }
        self.persist_locked(&st).await?;
        Ok(true)
    }

    /// Record what an appliance told `/cluster/join` about sharing its compute.
    /// Returns `true` if anything changed, so the handler knows whether to kick
    /// the reconciler.
    ///
    /// Deliberately independent of whether the id has a tenant record: see the
    /// module header. A box may join the mesh before — or without — registering
    /// for a master-proxy tunnel, and losing its window in that case would be
    /// silent, because `losos-mesh-join.service` is a `RemainAfterExit` oneshot
    /// that never runs again until the next boot.
    pub(crate) async fn set_compute_window(
        &self,
        node_name: &str,
        window: ComputeWindow,
    ) -> Result<bool, RegistryError> {
        let mut st = self.inner.lock().await;
        if st.windows.get(node_name) == Some(&window) {
            return Ok(false);
        }
        st.windows.insert(node_name.to_string(), window);
        self.persist_locked(&st).await?;
        Ok(true)
    }

    /// Snapshot the compute windows for the reconciler to publish.
    #[must_use]
    pub async fn compute_windows(&self) -> BTreeMap<String, ComputeWindow> {
        self.inner.lock().await.windows.clone()
    }

    /// Drop every compute window whose node name is not in `keep`, and
    /// persist if that removed anything.
    ///
    /// The operator whitelist is the authority for hostnames and for tunnels,
    /// and it is the authority here too: a tenant the operator has deleted from
    /// `losos.edgeGateway.tenants` must not keep steering the taint on a node it owns.
    /// Without this the map only ever grows, since nothing else ages a window
    /// out — a window has no `last_seen` and outlives the heartbeat TTL by
    /// design.
    pub(crate) async fn retain_windows(&self, keep: &HashSet<&str>) -> Result<bool, RegistryError> {
        let mut st = self.inner.lock().await;
        let before = st.windows.len();
        st.windows.retain(|node, _| keep.contains(node.as_str()));
        if st.windows.len() == before {
            return Ok(false);
        }
        self.persist_locked(&st).await?;
        Ok(true)
    }

    /// Refresh `last_seen` for a known tenant. Returns `false` if the id is
    /// unknown — the appliance should re-register. Performs no IO, so it
    /// cannot fail.
    /// Record what an appliance said about being busy.
    ///
    /// Silently ignores an unknown id: the heartbeat handler answers that case
    /// with "re-register", and inventing a tenant here would let an
    /// unauthenticated-looking path create one.
    pub async fn record_idle(&self, id: &str, idle: bool) {
        let mut st = self.inner.lock().await;
        if let Some(t) = st.tenants.get_mut(id) {
            t.idle = Some((idle, Instant::now()));
        }
    }

    /// Node names currently reporting idle, with a report no older than `ttl`.
    ///
    /// Keyed by node name rather than appliance id because that is what the
    /// taint script matches on, and the join route forces the two equal.
    ///
    /// Stale is busy. An appliance that stopped heartbeating has not told us it
    /// went back to work — it has told us nothing — and the mesh must not keep
    /// scheduling onto a box on the strength of a report from an hour ago.
    pub async fn idle_nodes(&self, ttl: std::time::Duration) -> std::collections::BTreeSet<String> {
        let now = Instant::now();
        let st = self.inner.lock().await;
        st.tenants
            .iter()
            .filter_map(|(id, t)| match t.idle {
                Some((true, at)) if now.duration_since(at) <= ttl => Some(id.clone()),
                _ => None,
            })
            .collect()
    }

    /// Record what an appliance said it lends to AI models. Zero is nothing.
    /// Ignores an unknown id, like [`Registry::record_idle`].
    pub async fn record_llm(&self, id: &str, mib: u64) {
        let mut st = self.inner.lock().await;
        if let Some(t) = st.tenants.get_mut(id) {
            t.llm = (mib > 0).then(|| (mib, Instant::now()));
        }
    }

    /// The boxes lending memory to AI models now, with a report no older
    /// than `ttl`: id, tunnel port and MiB, sorted by id. Stale is lending
    /// nothing, for the reason [`Registry::idle_nodes`] gives.
    pub async fn lenders(&self, ttl: std::time::Duration) -> Vec<(String, u16, u64)> {
        let now = Instant::now();
        let st = self.inner.lock().await;
        let mut out: Vec<(String, u16, u64)> = st
            .tenants
            .iter()
            .filter_map(|(id, t)| match t.llm {
                Some((mib, at)) if now.duration_since(at) <= ttl => {
                    Some((id.clone(), t.tunnel_port, mib))
                }
                _ => None,
            })
            .collect();
        out.sort();
        out
    }

    /// Record what `id` said about the names it ends TLS for itself
    /// (`crate::passthrough`). Persisted when it changed, so the routes
    /// after a restart are the ones the box last asked for. Returns whether
    /// it changed; an unknown id changes nothing.
    ///
    /// # Errors
    /// `registry.json` could not be written.
    pub async fn record_tls(
        &self,
        id: &str,
        tls: Option<Vec<String>>,
    ) -> Result<bool, RegistryError> {
        let tls = tls.map(crate::passthrough::clean);
        let mut st = self.inner.lock().await;
        match st.tenants.get_mut(id) {
            Some(t) if t.tls != tls => t.tls = tls,
            _ => return Ok(false),
        }
        self.persist_locked(&st).await?;
        Ok(true)
    }

    pub async fn heartbeat(&self, id: &str) -> bool {
        let mut st = self.inner.lock().await;
        if let Some(t) = st.tenants.get_mut(id) {
            t.last_seen = Instant::now();
            true
        } else {
            false
        }
    }

    /// Remove a tenant and persist the change. A no-op for an unknown id —
    /// including the persist, so a stray deregister costs no write.
    pub(crate) async fn deregister(&self, id: &str) -> Result<(), RegistryError> {
        let mut st = self.inner.lock().await;
        if st.tenants.remove(id).is_none() {
            return Ok(());
        }
        self.persist_locked(&st).await
    }

    /// Remove tenants whose `last_seen` is older than `ttl`. Returns `true` if
    /// anything changed so the caller knows to reconcile.
    pub async fn prune(&self, ttl: Duration) -> bool {
        let now = Instant::now();
        let mut st = self.inner.lock().await;
        let before = st.tenants.len();
        st.tenants
            .retain(|_, t| now.duration_since(t.last_seen) < ttl);
        if st.tenants.len() == before {
            return false;
        }
        // best-effort persist: a prune-write failure is non-fatal — the next
        // register/heartbeat retries, and the in-memory state stays
        // authoritative for config generation.
        if let Err(e) = self.persist_locked(&st).await {
            tracing::warn!(
                target: Action::LoadRegistry.target(),
                "prune persist failed (in-memory state still authoritative): {e}",
            );
        }
        true
    }

    /// Snapshot the live *direct* tenants (sorted by id for determinism) for
    /// config generation; the relayed ones come from [`Registry::relayed`].
    /// Tokens are deliberately NOT read here — the reconciler
    /// enriches views from the on-disk token files so the secret stays the
    /// single source of truth.
    #[must_use]
    /// The tenants heard from within `ttl`, relayed ones included.
    pub async fn alive(&self, ttl: Duration) -> std::collections::BTreeSet<String> {
        let st = self.inner.lock().await;
        let now = Instant::now();
        st.tenants
            .iter()
            .filter(|(_, t)| now.duration_since(t.last_seen) < ttl)
            .map(|(id, _)| id.clone())
            .collect()
    }

    pub async fn views(&self) -> Vec<TenantView> {
        let st = self.inner.lock().await;
        let direct = st.tenants.iter().filter(|(_, t)| t.via.is_none());
        let mut v: Vec<TenantView> = direct
            .map(|(id, t)| TenantView {
                id: id.clone(),
                hostname: t.hostname.clone(),
                tunnel_port: t.tunnel_port,
                token: String::new(), // the reconciler fills it in
                llm_port: None,
                tls: t.tls.clone(),
                serve_port: None,
                machines: Vec::new(),
            })
            .collect();
        v.sort_by(|a, b| a.id.cmp(&b.id));
        v
    }

    /// Everything the registry knows, as plain data that can travel to another
    /// process: tenants with their ports and *how long ago* each was seen, the
    /// last idle report with its own age, and the compute windows.
    ///
    /// This exists for a host that has no durable local disk. `registry.json`
    /// (see [`Registry::load`]) is the self-hosted edge's store and omits
    /// liveness on purpose — a restarting edge grants every tenant grace. A
    /// host that is recreated on every request cannot afford that: with grace
    /// on each import the heartbeat TTL would never elapse and a dead box would
    /// stay routed forever. So the snapshot carries ages, and
    /// [`Registry::import`] applies the TTL as it loads them. Ages rather than
    /// absolute timestamps because `last_seen` is a monotonic [`Instant`],
    /// which has no meaning outside the process that read it. No token is
    /// carried: the whitelist's token files stay the only place a secret lives.
    #[must_use]
    pub async fn export(&self) -> Snapshot {
        let now = Instant::now();
        let st = self.inner.lock().await;
        Snapshot {
            tenants: st
                .tenants
                .iter()
                .map(|(id, t)| {
                    (
                        id.clone(),
                        SnapshotTenant {
                            hostname: t.hostname.clone(),
                            tunnel_port: t.tunnel_port,
                            seen_ago_secs: now.duration_since(t.last_seen).as_secs(),
                            idle: t
                                .idle
                                .map(|(idle, at)| (idle, now.duration_since(at).as_secs())),
                            via: t.via.clone(),
                        },
                    )
                })
                .collect(),
            compute_windows: st.windows.clone(),
        }
    }

    /// Replace the live state with `snap`, applying the same validation as
    /// [`Registry::load`] and dropping every tenant whose `seen_ago_secs` has
    /// reached `ttl` — the prune the reconciler would have done had this
    /// process been alive to do it.
    ///
    /// Does not touch `registry.json`: on the host this is for, the imported
    /// snapshot *is* the durable copy and the local file is scratch. The
    /// self-hosted edge never calls this.
    ///
    /// An age that cannot be represented on this process's monotonic clock
    /// (the host booted more recently than the tenant was last seen) is clamped
    /// to "just now". That grants at most one TTL of grace right after a boot,
    /// which is the same allowance [`Registry::load`] makes for every tenant on
    /// every restart; refusing the tenant instead would drop a live box because
    /// the machine under it is new. An idle report in the same position is
    /// dropped, because stale is busy and a report whose age is unknown is not
    /// a report of idleness.
    pub async fn import(&self, snap: Snapshot, ttl: Duration) {
        let (lo, hi) = self.port_range;
        let now = Instant::now();
        let mut st = self.inner.lock().await;
        st.tenants.clear();
        st.windows.clear();
        let mut claimed: HashSet<u16> = HashSet::new();
        for (id, t) in snap.tenants {
            if id.trim().is_empty() || t.hostname.trim().is_empty() {
                tracing::warn!(
                    target: Action::LoadRegistry.target(),
                    "dropping snapshot entry with empty id or hostname",
                );
                continue;
            }
            if t.tunnel_port < lo || t.tunnel_port > hi {
                tracing::warn!(
                    target: Action::LoadRegistry.target(),
                    "dropping tenant {id}: port {} outside range {lo}-{hi}",
                    t.tunnel_port,
                );
                continue;
            }
            let age = Duration::from_secs(t.seen_ago_secs);
            if age >= ttl {
                tracing::info!(
                    target: Action::LoadRegistry.target(),
                    "pruning tenant {id}: last seen {}s ago, TTL {}s",
                    t.seen_ago_secs,
                    ttl.as_secs(),
                );
                continue;
            }
            if !claimed.insert(t.tunnel_port) {
                tracing::warn!(
                    target: Action::LoadRegistry.target(),
                    "dropping tenant {id}: port {} already claimed",
                    t.tunnel_port,
                );
                continue;
            }
            let idle = t.idle.and_then(|(idle, ago)| {
                let ago = Duration::from_secs(ago);
                if ago >= ttl {
                    return None;
                }
                now.checked_sub(ago).map(|at| (idle, at))
            });
            st.tenants.insert(
                id,
                Tenant {
                    hostname: t.hostname,
                    tunnel_port: t.tunnel_port,
                    last_seen: now.checked_sub(age).unwrap_or(now),
                    idle,
                    llm: None,
                    via: t.via,
                    gateway: None,
                    // Not carried by a snapshot: the Vercel host it serves
                    // has no Traefik to pass TLS through.
                    tls: None,
                },
            );
        }
        for (node, window) in snap.compute_windows {
            if node.trim().is_empty()
                || !valid_hhmm(&window.window_start)
                || !valid_hhmm(&window.window_end)
            {
                tracing::warn!(
                    target: Action::LoadRegistry.target(),
                    "dropping compute window for {node:?}: malformed",
                );
                continue;
            }
            st.windows.insert(node, window);
        }
    }

    /// Serialize and persist the registry atomically. Takes the live state by
    /// reference so it can only be called by a holder of the lock — snapshot
    /// and write are then one critical section and two writers cannot
    /// interleave at `registry.json`. The temp + fsync + rename itself runs on
    /// `spawn_blocking` (rename atomicity is a filesystem concern).
    async fn persist_locked(&self, st: &State) -> Result<(), RegistryError> {
        let file = RegistryFile {
            compute_windows: st.windows.clone(),
            tenants: st
                .tenants
                .iter()
                .map(|(id, t)| {
                    (
                        id.clone(),
                        RegistryFileTenant {
                            hostname: t.hostname.clone(),
                            port: t.tunnel_port,
                            via: t.via.clone(),
                            tls: t.tls.clone(),
                        },
                    )
                })
                .collect(),
        };
        let bytes = serde_json::to_vec_pretty(&file)?;
        if let Some(parent) = self.path.parent() {
            // best-effort: the dir normally exists (StateDirectory).
            let _ = tokio::fs::create_dir_all(parent).await;
        }
        fsutil::atomic_write(&self.path, &bytes, 0o600).await?;
        Ok(())
    }
}

/// Allocate the lowest free port in `[lo, hi]`. Returns
/// [`RegistryError::PortRangeExhausted`] when none is free — never a sentinel.
fn alloc_port(map: &HashMap<String, Tenant>, (lo, hi): (u16, u16)) -> Result<u16, RegistryError> {
    let used: HashSet<u16> = map.values().map(|t| t.tunnel_port).collect();
    (lo..=hi)
        .find(|p| !used.contains(p))
        .ok_or(RegistryError::PortRangeExhausted { lo, hi })
}

/// Wrap in `Arc` so multiple axum handlers + the reconciler share one registry.
pub type Shared = Arc<Registry>;

/// The tenant other than `key` that holds `hostname`, if any. Names are
/// compared the way DNS compares them, without regard to case.
#[must_use]
pub fn holder_of<T: HostnameOf, S: std::hash::BuildHasher>(
    tenants: &HashMap<String, T, S>,
    hostname: &str,
    key: &str,
) -> Option<String> {
    tenants
        .iter()
        .find(|(k, t)| k.as_str() != key && t.hostname_of().eq_ignore_ascii_case(hostname))
        .map(|(k, _)| k.clone())
}

/// A record that names a hostname.
pub trait HostnameOf {
    fn hostname_of(&self) -> &str;
}

impl HostnameOf for Tenant {
    fn hostname_of(&self) -> &str {
        &self.hostname
    }
}
