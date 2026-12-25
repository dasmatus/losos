//! Custom domains for boxes behind a local edge: the route table an official
//! edge keeps, and the relay pass that binds a box to its local edge.
//!
//! [`crate::domains`] routes an owner's domain to their box when the box
//! registered with the official edge itself. A box on a site with its own
//! gateway registers with that gateway instead, and reaches the official
//! edge only as a relayed tenant `<spoke>.<box>` ([`crate::relay`]). This
//! module lets its domains follow it there, under three rules:
//!
//! * **Only an official edge routes a domain.** The claims, the DNS checks
//!   and the certificates stay where [`crate::domains`] put them; a local
//!   edge never serves a zone or asks Let's Encrypt for anything. It carries
//!   the traffic the official edge hands it to the box, as it already does
//!   for the box's relayed hostname.
//! * **The box says which local edge it is behind.** A spoke is anyone's
//!   machine, so its word that "my box `mattbox` is your tenant `mattbox`"
//!   is worth nothing on its own: it would let any site take another box's
//!   domains (and the certificates the official edge would issue for them).
//!   The box therefore fetches a [relay pass](PassKey) from the official edge
//!   over its own authenticated `/domains/list`, and hands it to its local
//!   edge on every heartbeat; the local edge forwards it in `POST /relay`.
//!   The pass is an HMAC over the box id and the hour, under a key only the
//!   official edge holds, so a spoke can present it but not make one, and
//!   one that stops receiving it (the box moved on) loses the route within
//!   [`PASS_EPOCHS_VALID`] hours.
//! * **Only a box in the mesh is routed.** The box must have joined this
//!   edge's mesh (`/cluster/join`, which records its compute window under
//!   its own id): a box the operator let into the cluster, not merely one
//!   with a tunnel.
//!
//! The table is the registrar's own state, like `registry.json`: the
//! bindings `/relay` verified and the rows they produce live in memory and
//! in one file beside the registry (`relay-routes.json`, [`TableFile`]),
//! which the reconciler rewrites when the table changes and reads back on
//! start, so a restart keeps routing without waiting for every spoke's next
//! `/relay`. The rows in the file are for the operator to read; only the
//! bindings are loaded, and the table is planned again from them. The
//! local edge gets its own rows back in the `/relay` answer
//! ([`crate::relay::RelayResp::routes`]).

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;

use ring::hmac;

use crate::identity::{from_hex, to_hex};
use ring::rand::{SecureRandom, SystemRandom};
use serde::{Deserialize, Serialize};

use crate::fsutil::atomic_write;

/// One relay pass covers the hour it was issued in.
pub const PASS_EPOCH_SECS: u64 = 3600;
/// Hours a pass stays good: the one it was issued in and the two before
/// now. A box refreshes its pass every few minutes, so this is slack for a
/// box or an edge that was down for a while, and also the longest a spoke
/// the box has left can keep presenting an old one.
pub const PASS_EPOCHS_VALID: u64 = 3;
/// Version prefix of a pass. Bump with the HMAC's domain separation string.
pub const PASS_PREFIX: &str = "v1";
/// Longest pass accepted on the wire: `v1.` + an epoch + `.` + 64 hex.
pub const MAX_PASS_LEN: usize = 96;
/// The pass key file holds a secret.
const PASS_KEY_FILE_MODE: u32 = 0o600;

/// The official edge's relay-pass key.
pub struct PassKey(hmac::Key);

impl std::fmt::Debug for PassKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("PassKey(..)")
    }
}

impl PassKey {
    /// A key from 32 raw bytes.
    #[must_use]
    pub fn from_bytes(bytes: &[u8]) -> Self {
        Self(hmac::Key::new(hmac::HMAC_SHA256, bytes))
    }

    /// Read the key file (64 hex characters), making it on first start.
    ///
    /// # Errors
    /// The file exists but is not 64 hex characters, or cannot be read or
    /// written.
    pub async fn load_or_create(path: &Path) -> std::io::Result<Self> {
        match tokio::fs::read_to_string(path).await {
            Ok(text) => {
                let text = text.trim();
                match from_hex(text) {
                    Some(bytes) if bytes.len() == 32 => Ok(Self::from_bytes(&bytes)),
                    _ => Err(std::io::Error::new(
                        std::io::ErrorKind::InvalidData,
                        format!("{} is not 64 hex characters", path.display()),
                    )),
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                let mut bytes = [0u8; 32];
                SystemRandom::new()
                    .fill(&mut bytes)
                    .map_err(|_| std::io::Error::other("the system RNG failed"))?;
                atomic_write(path, to_hex(&bytes).as_bytes(), PASS_KEY_FILE_MODE).await?;
                Ok(Self::from_bytes(&bytes))
            }
            Err(e) => Err(e),
        }
    }

    fn mac(&self, box_id: &str, epoch: u64) -> hmac::Tag {
        hmac::sign(
            &self.0,
            format!("losos-relay-pass-v1\n{box_id}\n{epoch}\n").as_bytes(),
        )
    }

    /// The pass for `box_id` at `now` (Unix seconds).
    #[must_use]
    pub fn issue(&self, box_id: &str, now: u64) -> String {
        let epoch = now / PASS_EPOCH_SECS;
        format!(
            "{PASS_PREFIX}.{epoch}.{}",
            to_hex(self.mac(box_id, epoch).as_ref())
        )
    }

    /// The pass's epoch when it is this key's pass for `box_id` and still
    /// good at `now`; `None` for anything else.
    #[must_use]
    pub fn verify(&self, box_id: &str, pass: &str, now: u64) -> Option<u64> {
        if !well_formed_pass(pass) {
            return None;
        }
        let mut parts = pass.splitn(3, '.');
        let (_, epoch, tag) = (parts.next()?, parts.next()?, parts.next()?);
        let epoch: u64 = epoch.parse().ok()?;
        let current = now / PASS_EPOCH_SECS;
        if epoch > current || current - epoch >= PASS_EPOCHS_VALID {
            return None;
        }
        let tag = from_hex(tag)?;
        hmac::verify(
            &self.0,
            format!("losos-relay-pass-v1\n{box_id}\n{epoch}\n").as_bytes(),
            &tag,
        )
        .ok()
        .map(|()| epoch)
    }
}

/// Whether `s` has a pass's shape: `v1.<digits>.<64 hex>`. Checked before a
/// spoke keeps a box's pass in memory, so a heartbeat cannot park arbitrary
/// bytes there.
#[must_use]
pub fn well_formed_pass(s: &str) -> bool {
    if s.len() > MAX_PASS_LEN {
        return false;
    }
    let mut parts = s.splitn(3, '.');
    let (Some(v), Some(epoch), Some(tag)) = (parts.next(), parts.next(), parts.next()) else {
        return false;
    };
    v == PASS_PREFIX
        && !epoch.is_empty()
        && epoch.len() <= 20
        && epoch.bytes().all(|b| b.is_ascii_digit())
        && tag.len() == 64
        && tag
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}

/// Which local edge vouched for a box, and with a pass from which hour.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Binding {
    pub spoke: String,
    pub epoch: u64,
}

/// The bindings `/relay` has verified, keyed by box id. Kept in
/// [`TableFile`] across restarts; one that outlived its pass is ignored by
/// [`Bindings::get`] and dropped by the next [`Bindings::record`] of its
/// spoke.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Bindings(BTreeMap<String, Binding>);

impl Bindings {
    /// Record what spoke `spoke` just listed: `vouched` maps each box it
    /// relays with a good pass to that pass's epoch. A box this spoke held
    /// and now lists without a good pass, or no longer lists, is released.
    /// A box another spoke holds moves only to a pass at least as new, so a
    /// spoke the box has left cannot take it back with an old pass.
    pub fn record(&mut self, spoke: &str, vouched: &HashMap<String, u64>) {
        self.0
            .retain(|id, b| b.spoke != spoke || vouched.contains_key(id));
        for (id, &epoch) in vouched {
            match self.0.get_mut(id) {
                Some(b) if b.spoke == spoke => b.epoch = b.epoch.max(epoch),
                Some(b) if b.epoch > epoch => {}
                _ => {
                    self.0.insert(
                        id.clone(),
                        Binding {
                            spoke: spoke.to_string(),
                            epoch,
                        },
                    );
                }
            }
        }
    }

    /// The box's binding, if one is still within [`PASS_EPOCHS_VALID`].
    #[must_use]
    pub fn get(&self, box_id: &str, now: u64) -> Option<&Binding> {
        let current = now / PASS_EPOCH_SECS;
        self.0
            .get(box_id)
            .filter(|b| current.saturating_sub(b.epoch) < PASS_EPOCHS_VALID)
    }
}

/// One route: `domain` is served by the relayed tenant `service`
/// (`<spoke>.<tenant>`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RouteRow {
    pub domain: String,
    pub tenant: String,
    pub spoke: String,
    pub service: String,
}

/// The table's key of a route: `<spoke>/<box>/<domain>`.
#[must_use]
pub fn row_key(row: &RouteRow) -> String {
    format!("{}/{}/{}", row.spoke, row.tenant, row.domain)
}

/// What the reconciler knows when it plans the table.
#[derive(Debug)]
pub struct PlanInput<'a> {
    /// Every host name a tenant should answer on: its name in the edge's
    /// zone and its live custom domains, keyed by tenant id.
    pub hosts: &'a BTreeMap<String, Vec<String>>,
    /// Ids of tenants that registered here themselves and are live.
    pub direct_live: &'a HashSet<String>,
    /// Keys (`<spoke>.<box>`) of relayed tenants that are live.
    pub relayed_live: &'a HashSet<String>,
    /// Ids of boxes in this edge's mesh.
    pub mesh: &'a HashSet<String>,
    pub bindings: &'a Bindings,
    pub now: u64,
}

/// The route table, keyed by [`row_key`]. Pure.
///
/// A tenant that is live here itself is routed directly and gets no row:
/// the direct path is always preferred. Otherwise a row per host name when
/// the box has a fresh binding, the spoke it names relays it right now, and
/// the box is in the mesh.
#[must_use]
pub fn plan(input: &PlanInput<'_>) -> BTreeMap<String, RouteRow> {
    let mut rows = BTreeMap::new();
    for (tenant, names) in input.hosts {
        if input.direct_live.contains(tenant) || !input.mesh.contains(tenant) {
            continue;
        }
        let Some(binding) = input.bindings.get(tenant, input.now) else {
            continue;
        };
        let service = format!("{}.{tenant}", binding.spoke);
        if !input.relayed_live.contains(&service) {
            continue;
        }
        for domain in names {
            let row = RouteRow {
                domain: domain.clone(),
                tenant: tenant.clone(),
                spoke: binding.spoke.clone(),
                service: service.clone(),
            };
            rows.insert(row_key(&row), row);
        }
    }
    rows
}

/// What `relay-routes.json` holds: the bindings, which a restart reloads,
/// and the rows they produced when the file was written, which nothing
/// reads back.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct TableFile {
    pub bindings: Bindings,
    pub routes: Vec<RouteRow>,
}

impl TableFile {
    /// The file's text for `bindings` and `table`: pretty JSON, rows in key
    /// order, so it changes only when the table does.
    #[must_use]
    pub(crate) fn render(bindings: &Bindings, table: &BTreeMap<String, RouteRow>) -> String {
        let file = Self {
            bindings: bindings.clone(),
            routes: table.values().cloned().collect(),
        };
        let mut text = serde_json::to_string_pretty(&file).expect("the route table serializes");
        text.push('\n');
        text
    }

    /// The bindings in the file at `path`; none when there is no file yet.
    ///
    /// # Errors
    /// The file cannot be read or is not a table file.
    pub async fn load_bindings(path: &Path) -> std::io::Result<Bindings> {
        match tokio::fs::read(path).await {
            Ok(bytes) => serde_json::from_slice::<Self>(&bytes)
                .map(|f| f.bindings)
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Bindings::default()),
            Err(e) => Err(e),
        }
    }
}

#[cfg(test)]
mod tests;
