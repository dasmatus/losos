//! Secondary clusters: the gateways on one LAN that serve the same boxes.
//!
//! `LosOS` has three tiers of connection ([`Tier`],
//! handbook/docs/in-depth/edge-federation.md, "Three tiers"):
//!
//! * **primary**: the main cluster, edges joined to edges: every local
//!   gateway with an uplink and the official edges it relays through
//!   ([`crate::relay`]);
//! * **secondary**: a secondary cluster, boxes joined to the local edge gateways
//!   of their LAN;
//! * **tertiary**: a box talking to an official edge directly, which a box
//!   does only when no gateway of its own cluster answers.
//!
//! This module is the secondary tier. A LAN may run several gateways. Those
//! that carry the same cluster name and secret (started on the first
//! gateway's manage page and joined on the others', both writing the
//! runtime [`ClusterFile`]) behave as one: every pass each gateway POSTs a
//! [`SyncMsg`] to its peers and reads theirs back. Two things travel:
//!
//! * **the enrolled boxes**, with their tokens, so a box that enrolled with
//!   one gateway is let in by every other gateway of the cluster when its
//!   own gateway goes away, without a second first contact;
//! * **when each gateway last heard each box**, so exactly one gateway, the
//!   one that heard the box most recently, relays it to the main cluster
//!   ([`Peers::holds`]). A box talks to one gateway at a time, so the
//!   freshest heartbeat names that gateway, and the hub's route for the box
//!   moves with it instead of two gateways fighting over one service.
//!
//! Ages, not timestamps, cross the wire for the second part, so the rule does
//! not depend on the gateways' clocks agreeing. The message as a whole is
//! signed with HMAC-SHA256 under the cluster secret and carries the sender's
//! clock ([`fresh`]), which bounds a replay to a few minutes. A box's token
//! crosses the LAN in the clear here exactly as it does on every heartbeat
//! the box sends; the secret itself never does.
//!
//! What lives here is the pure half and the peer table. The loop, the route
//! and the enrolment of a peer's boxes are in `server.rs`, beside the state
//! they need.

mod faults;

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::time::{Duration, Instant};

use ring::hmac;
use serde::{Deserialize, Serialize};

use crate::identity::{from_hex, to_hex};
use crate::relay::{dns_label, dns_name};

/// Where a peer gateway is synced with.
pub const SYNC_ROUTE: &str = "/cluster/secondary/sync";
/// The header carrying a sync message's MAC, on the request and the answer.
pub const MAC_HEADER: &str = "x-losos-cluster-mac";
/// Most peers one gateway keeps. A LAN has a handful of gateways; past this
/// a list is a bug or somebody filling the table, and the rest is ignored.
pub const MAX_PEERS: usize = 16;
/// How far a message's clock may be from ours.
pub const MAX_SKEW_SECS: u64 = 300;
/// Shortest cluster secret accepted: 128 bits as hex.
pub const MIN_SECRET_LEN: usize = 32;
/// Domain separation for the MAC. Bump with the message shape.
const MAC_CONTEXT: &[u8] = b"losos-secondary-v1\n";

/// The runtime file the manage page writes on a start or a join: the cluster this
/// gateway belongs to, its own name in it, the shared secret and the peers it
/// was told about. Absent means the gateway is in no secondary cluster, and
/// nothing is synced.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get, take(name, member), build)]
pub struct ClusterFile {
    name: String,
    /// This edge gateway's name in the cluster (its host name).
    member: String,
    secret: String,
    /// Registrar URLs of the gateways this one was joined through. The
    /// founder's list is empty: it learns the others when they first sync.
    #[serde(default)]
    peers: Vec<String>,
}

/// The secondary half of `serve`'s options (`--secondary-file`).
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(file, self_url, self_tunnel), copy(interval), build)]
pub struct SecondaryOpts {
    /// Where the [`ClusterFile`] is. Re-read every pass, so writing or
    /// removing it needs no restart.
    file: String,
    /// This edge gateway's registrar URL as its peers and boxes reach it
    /// (`losos.edgeGateway.lan.url`).
    self_url: String,
    /// Where this edge gateway's tunnel listens (`losos.edgeGateway.lan.tunnelEndpoint`).
    self_tunnel: String,
    /// How often peers are synced. Well under the heartbeat TTL.
    interval: Duration,
}

/// One box in a [`SyncMsg`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get(id, hostname, token), build)]
pub struct SyncBox {
    id: String,
    hostname: String,
    /// The token the box enrolled with. Empty for a box the sender knows
    /// from its operator's whitelist rather than from enrolment: that row is
    /// the sender's operator's, not the cluster's.
    #[serde(default)]
    token: String,
    /// Seconds since the sender last heard the box, when it is live there.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    seen_ago_secs: Option<u64>,
}

/// What gateways of one cluster tell each other every pass.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get(member, boxes, peers), build)]
pub struct SyncMsg {
    cluster: String,
    member: String,
    /// The sender's registrar URL.
    url: String,
    /// The sender's tunnel endpoint, `host:port`.
    tunnel: String,
    /// The sender's clock, Unix seconds.
    at: u64,
    boxes: Vec<SyncBox>,
    /// Every peer URL the sender knows, so a gateway joined through one
    /// peer meets the rest.
    #[serde(default)]
    peers: Vec<String>,
}

/// The tier of one connection. Which one a link is follows from the two
/// ends: edge to edge is primary, box to a local edge gateway secondary, box to an
/// official edge (any edge that is not a gateway) tertiary.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Tier {
    Primary,
    Secondary,
    Tertiary,
}

/// What an edge is to the boxes that reach it, from [`Info::role`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    /// A local edge gateway: it enrols boxes on its LAN or belongs to a
    /// secondary cluster. A box's link to it is secondary.
    Gateway,
    /// Any other edge, an official one above all. A box's link to it is
    /// tertiary; a gateway's uplink to it is primary.
    #[default]
    Hub,
}

impl Role {
    /// The tier of a box's link to an edge of this role.
    #[must_use]
    pub fn box_tier(self) -> Tier {
        match self {
            Role::Gateway => Tier::Secondary,
            Role::Hub => Tier::Tertiary,
        }
    }
}

/// What a box (or a person with curl) reads from `GET /cluster/secondary`.
/// No secret, no token.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, losos_fields::Fields)]
#[fields(
    get(official_cluster, officials),
    set(cluster, member),
    edit(gateways),
    with(role, tier, main, official_cluster, officials),
    take(officials)
)]
pub struct Info {
    /// What this edge is to a box, and so which tier the box's link is.
    role: Role,
    /// The tier of the box links this edge serves (`role.box_tier()`), given
    /// so a reader need not know the rule.
    tier: Option<Tier>,
    /// The cluster this edge gateway belongs to; `None` when it is in none.
    cluster: Option<String>,
    /// This edge gateway's name in it.
    member: Option<String>,
    /// The gateways of the cluster that are answering, this one first.
    gateways: Vec<GatewayView>,
    /// Whether this edge gateway relays to a hub, i.e. holds a primary link into
    /// the main cluster.
    main: bool,
    /// The official cluster an official edge sits in (`crate::official`).
    #[serde(
        default,
        rename = "officialCluster",
        skip_serializing_if = "Option::is_none"
    )]
    official_cluster: Option<String>,
    /// The official edges it lists, its own cluster's and the others'.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    officials: Vec<crate::official::OfficialPeer>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get(member, url), build)]
pub struct GatewayView {
    member: String,
    url: String,
    tunnel: String,
}

/// `http://` or `https://`, a host, nothing else a client would read as
/// something else. Peer URLs come off the LAN.
#[must_use]
pub fn plain_url(url: &str) -> bool {
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"));
    rest.is_some_and(|rest| {
        !rest.is_empty()
            && rest.len() <= 253
            && rest
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b":.-_[]/".contains(&b))
    })
}

fn key(secret: &str) -> hmac::Key {
    hmac::Key::new(hmac::HMAC_SHA256, secret.as_bytes())
}

/// The MAC of a message body under the cluster secret, as hex.
#[must_use]
pub fn mac(secret: &str, body: &[u8]) -> String {
    let mut ctx = hmac::Context::with_key(&key(secret));
    ctx.update(MAC_CONTEXT);
    ctx.update(body);
    to_hex(ctx.sign().as_ref())
}

/// Whether `mac_hex` is the MAC of `body` under `secret`. Constant time.
#[must_use]
pub fn verify_mac(secret: &str, body: &[u8], mac_hex: &str) -> bool {
    let Some(tag) = from_hex(mac_hex.trim()) else {
        return false;
    };
    let mut msg = Vec::with_capacity(MAC_CONTEXT.len() + body.len());
    msg.extend_from_slice(MAC_CONTEXT);
    msg.extend_from_slice(body);
    hmac::verify(&key(secret), &msg, &tag).is_ok()
}

/// Whether a message stamped `at` may be taken at `now`.
#[must_use]
pub fn fresh(at: u64, now: u64) -> bool {
    at.abs_diff(now) <= MAX_SKEW_SECS
}

/// A box listed in a message, if it is well formed enough to enrol: a
/// DNS-label id, a DNS hostname, a token. A box with no token is only
/// timing information.
#[must_use]
pub fn enrollable(b: &SyncBox) -> bool {
    dns_label(&b.id) && dns_name(&b.hostname) && !b.token.trim().is_empty()
}

#[derive(Debug, Clone)]
struct PeerState {
    url: String,
    tunnel: String,
    last: Instant,
    /// When the peer last heard each box, as of its last message.
    seen: HashMap<String, Instant>,
}

/// The peers of this edge gateway's cluster, as their messages describe them.
/// In memory only: a restarted gateway learns them again on the first pass
/// (the founder from its joiners' first sync, a joiner from its file).
#[derive(Debug, Default)]
pub struct Peers {
    inner: std::sync::Mutex<PeersInner>,
}

#[derive(Debug, Default)]
struct PeersInner {
    /// The cluster the table belongs to; a change of cluster empties it.
    cluster: Option<String>,
    by_member: BTreeMap<String, PeerState>,
    /// Peer URLs learned from messages, beside the file's own list.
    learned: BTreeSet<String>,
}

impl Peers {
    fn lock(&self) -> std::sync::MutexGuard<'_, PeersInner> {
        self.inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Take a peer's message, received at `now`. `self_url` keeps this
    /// gateway out of its own peer list.
    pub fn record(&self, msg: &SyncMsg, self_url: &str, now: Instant) {
        let mut inner = self.lock();
        if inner.cluster.as_deref() != Some(msg.cluster.as_str()) {
            *inner = PeersInner {
                cluster: Some(msg.cluster.clone()),
                ..PeersInner::default()
            };
        }
        if !inner.by_member.contains_key(&msg.member) && inner.by_member.len() >= MAX_PEERS {
            return;
        }
        let seen = msg
            .boxes
            .iter()
            .filter_map(|b| {
                let ago = Duration::from_secs(b.seen_ago_secs?);
                Some((b.id.clone(), now.checked_sub(ago).unwrap_or(now)))
            })
            .collect();
        inner.by_member.insert(
            msg.member.clone(),
            PeerState {
                url: msg.url.clone(),
                tunnel: msg.tunnel.clone(),
                last: now,
                seen,
            },
        );
        for url in std::iter::once(&msg.url).chain(&msg.peers) {
            if url != self_url && plain_url(url) && inner.learned.len() < MAX_PEERS {
                inner.learned.insert(url.clone());
            }
        }
    }

    /// Forget everything: the gateway left its cluster.
    pub fn clear(&self) {
        *self.lock() = PeersInner::default();
    }

    /// Every peer URL to sync with: the file's and the learned ones, without
    /// this edge gateway's own, sorted and capped.
    #[must_use]
    pub fn urls(&self, file: &ClusterFile, self_url: &str) -> Vec<String> {
        let mut inner = self.lock();
        if inner.cluster.as_deref() != Some(file.name.as_str()) {
            *inner = PeersInner {
                cluster: Some(file.name.clone()),
                ..PeersInner::default()
            };
        }
        let mut all: BTreeSet<String> = inner.learned.clone();
        all.extend(file.peers.iter().cloned());
        all.remove(self_url);
        all.into_iter().take(MAX_PEERS).collect()
    }

    /// The peers heard from within `within`, by member name.
    #[must_use]
    pub fn alive(&self, within: Duration, now: Instant) -> Vec<GatewayView> {
        self.lock()
            .by_member
            .iter()
            .filter(|(_, p)| now.duration_since(p.last) < within)
            .map(|(member, p)| GatewayView {
                member: member.clone(),
                url: p.url.clone(),
                tunnel: p.tunnel.clone(),
            })
            .collect()
    }

    /// Whether this edge gateway (`member`), which last heard `box_id` at
    /// `mine`, is the one that relays it: no peer heard it more recently,
    /// and on a tie the lower name wins.
    #[must_use]
    pub fn holds(&self, member: &str, box_id: &str, mine: Instant) -> bool {
        self.lock().by_member.iter().all(|(peer, p)| {
            p.seen
                .get(box_id)
                .is_none_or(|&theirs| holder_is_mine((mine, member), (theirs, peer)))
        })
    }

    /// Known peers' URLs with the boxes they hold, for the manage page,
    /// `GET /cluster/secondary` and the tests.
    #[must_use]
    pub fn members(&self) -> Vec<String> {
        self.lock().by_member.keys().cloned().collect()
    }
}

/// The holder rule between two gateways that both heard a box: the fresher
/// hearing wins; on an exact tie the lower member name, so the two agree.
#[must_use]
pub fn holder_is_mine(mine: (Instant, &str), theirs: (Instant, &str)) -> bool {
    match mine.0.cmp(&theirs.0) {
        std::cmp::Ordering::Greater => true,
        std::cmp::Ordering::Less => false,
        std::cmp::Ordering::Equal => mine.1 <= theirs.1,
    }
}

#[cfg(test)]
mod tests;
