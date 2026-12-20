//! Domain types and their JSON encodings.
//!
//! Every shape here is a wire contract consumed by the admin SPA, the VM tests
//! and `losos-ctl`'s stdout; `backend/schema.json` is the specification and
//! field order is significant. The decoding side is deliberately lenient in two
//! places (see [`State`]) because a corrupt state file must degrade to a fresh
//! appliance rather than take the admin UI down with it.

use serde::{Deserialize, Serialize};

mod switch;
pub use switch::Switch;

/// Sharing posture. `local` keeps storage private; `mesh` joins the Docker
/// Swarm cluster (and is the sole source of truth for `sharingMyStorage`).
/// It used to mean the Tahoe-LAFS grid; Tahoe is gone, but the two wire
/// spellings are unchanged because `state.json` files, the VM tests and the
/// admin SPA all carry them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Local,
    Mesh,
}

impl Mode {
    /// The wire spelling (`"local"` / `"mesh"`).
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Mode::Local => "local",
            Mode::Mesh => "mesh",
        }
    }

    /// Exact-match parse; anything else is `None`. Callers at every transport
    /// boundary reject `None` with the message
    /// `mode must be 'local' or 'mesh'`.
    #[must_use]
    pub fn parse(s: &str) -> Option<Mode> {
        match s {
            "local" => Some(Mode::Local),
            "mesh" => Some(Mode::Mesh),
            _ => None,
        }
    }
}

/// Lifecycle of the last or current `nixos-rebuild`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RebuildState {
    Idle,
    Building,
    Done,
    Failed,
}

impl RebuildState {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            RebuildState::Idle => "idle",
            RebuildState::Building => "building",
            RebuildState::Done => "done",
            RebuildState::Failed => "failed",
        }
    }
}

/// One tracked rebuild. Persisted inside [`State`]; never returned on its own.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rebuild {
    pub job: String,
    pub state: RebuildState,
    /// Absent in an older state file; decodes as 0.
    #[serde(default)]
    pub progress: i64,
    /// Absent in an older state file; decodes as "".
    #[serde(default)]
    pub message: String,
}

/// The persisted state at `$LOSOS_STATE_DIR/state.json`.
///
/// Two decode leniencies are deliberate and load-bearing:
///
///   * an unparseable `mode` falls back to [`Mode::Local`] instead of failing
///     the whole document (see [`de_mode_lenient`]), and
///   * a document that fails to parse outright is treated as [`State::default`]
///     by the reader in `io_backend`, not surfaced as an error.
///
/// Between them, a corrupt state file degrades to "fresh appliance" rather than
/// wedging the admin UI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct State {
    #[serde(deserialize_with = "de_mode_lenient")]
    pub mode: Mode,
    pub sharing: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rebuild: Option<Rebuild>,
    /// Whether an owner has ever claimed this box.
    ///
    /// False means nobody has set a password yet, and it is what opens the
    /// one-shot claim route (`POST /api/setup/claim`, see
    /// [`crate::losos::cmd_claim`]). It flips to true on the first successful
    /// claim and is never flipped back by anything short of a reinstall —
    /// notably not by `factory-reset`, which resets what the owner configured
    /// and not who owns the box.
    ///
    /// An *absent* field decodes as `true`. A state file written before this
    /// field existed belongs to a box that was already running, and therefore
    /// already set up; reading it as unclaimed reopened the unauthenticated
    /// claim route on every upgraded box, for the first caller on its LAN to
    /// reset the owner's password and walk off with the admin token. Nothing
    /// else guarded that: the claim route never checked for an existing
    /// password, whatever an earlier comment here said. A fresh box has no
    /// state file at all and gets [`State::default`], which is unclaimed.
    ///
    /// An explicit `false` on disk also decodes as `true`. A box upgraded from
    /// the vulnerable build had its first state write serialise `"claimed":
    /// false`, which the absent-field default never sees. So the file's
    /// *existence* is the marker, not its value: every writer of state needs
    /// the admin token (or root on the bus), which an unclaimed box cannot
    /// have, so a state file only ever belongs to a box that has an owner. The
    /// value is still written, and still read through [`State::default`] when
    /// there is no file.
    #[serde(
        default = "claimed_when_absent",
        deserialize_with = "claimed_when_on_disk"
    )]
    pub claimed: bool,
    /// The last or current backup or restore (`crate::backup`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub backup_job: Option<crate::backup::Job>,
    /// A full erase under way (`crate::erase`). The file this lives in is
    /// itself erased at the end, which is how a finished erase clears it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub erase: Option<crate::erase::Erase>,
    /// The sign-in name (`crate::people`) of the person who claimed the box
    /// and so owns its LosOS Cloud account: their password changes change
    /// that account's too.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
    /// The registrar URL of the company edge the owner let manage this box's
    /// LosOS Cloud, LosOS Repos and app settings (`crate::edge::manager_active`).
    /// `None`, the default, is nobody.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub managed_by: Option<String>,
    /// When (Unix seconds) the box turned sharing off by itself because no
    /// edge answered (`crate::edge::sharing_step`). `None` when it did not,
    /// or once it turned sharing back on or the owner switched it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sharing_paused_at: Option<u64>,
    /// Whether an edge answered since each kind of sharing was turned on.
    #[serde(flatten)]
    pub edge_seen: EdgeSeen,
    /// The same as `sharing_paused_at`, for `losos.sharingLocally`: when the
    /// box turned sharing with its local edge gateways off because none answered.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub local_sharing_paused_at: Option<u64>,
    /// An admin set `losos.hostName`: the box never draws its name again
    /// (`crate::host_name::clash`), even one that looks picked.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub host_name_chosen: bool,
    /// When the box last drew its name again on a clash (unix seconds): at
    /// most one a day, so a device answering for every name cannot keep the
    /// box rebuilding (`crate::host_name::clash`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub host_name_redrawn_at: Option<u64>,
}

/// Whether an edge answered since each kind of sharing was last turned on;
/// only then can an outage pause it. Two keys of `state.json`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EdgeSeen {
    /// An edge, since `losos.sharingMyStorage` was last turned on.
    #[serde(
        rename = "sharing_edge_seen",
        default,
        skip_serializing_if = "std::ops::Not::not"
    )]
    pub sharing: bool,
    /// A local edge gateway, since `losos.sharingLocally` was last turned on.
    #[serde(
        rename = "local_sharing_edge_seen",
        default,
        skip_serializing_if = "std::ops::Not::not"
    )]
    pub local: bool,
}

/// See [`State::claimed`]: a state file without the field predates it.
fn claimed_when_absent() -> bool {
    true
}

/// See [`State::claimed`]: whatever bool the file holds, a file means claimed.
fn claimed_when_on_disk<'de, D>(d: D) -> Result<bool, D::Error>
where
    D: serde::Deserializer<'de>,
{
    bool::deserialize(d).map(|_| true)
}

impl Default for State {
    /// `{"mode":"local","sharing":false,"rebuild":null,"claimed":false}` —
    /// what a fresh or unreadable appliance reports.
    ///
    /// `factory-reset` deliberately does NOT write this whole value: it keeps
    /// `claimed` as it found it. Resetting the settings an owner chose is not
    /// the same as forgetting that the box has an owner, and re-opening the
    /// claim route on a box already sitting on someone's LAN would hand the
    /// next person on that network a password prompt with no key in front of
    /// it. See [`crate::losos::cmd_factory_reset`].
    fn default() -> Self {
        State {
            mode: Mode::Local,
            sharing: false,
            rebuild: None,
            claimed: false,
            backup_job: None,
            erase: None,
            owner: None,
            managed_by: None,
            sharing_paused_at: None,
            edge_seen: EdgeSeen::default(),
            local_sharing_paused_at: None,
            host_name_chosen: false,
            host_name_redrawn_at: None,
        }
    }
}

/// Accept any string for `mode`, falling back to `local` when it isn't one of
/// the two known spellings.
fn de_mode_lenient<'de, D>(d: D) -> Result<Mode, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let raw = String::deserialize(d)?;
    Ok(Mode::parse(&raw).unwrap_or(Mode::Local))
}

/// The user-tunable `losos.*` options parsed out of `modules/overrides.nix`.
///
/// Field order matters: this is serialized straight to the settings response
/// and the admin SPA reads these exact key names.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Settings {
    pub sharing_my_storage: Switch,
    /// `losos.sharingLocally`: share as `kindashared`, with the local
    /// gateways of this box's own network only.
    pub sharing_locally: Switch,
    pub host_name: String,
    pub gpu_enable: Switch,
    pub proxy_enable: Switch,
    pub cluster_enable: Switch,
    pub share_compute: Switch,
    pub lend_enable: Switch,
    /// The nightly compute window, as two separate `HH:MM` fields rather than
    /// one `"23:00-07:00"` range. `options.nix` declares
    /// `losos.cluster.computeWindow.start` and `.end` as two options, and
    /// [`crate::overrides::lookup_nix`] reads exactly one `losos.<key> =
    /// <value>;` per line — a single combined key would need a second parser
    /// and a second validator to buy nothing. It also lets the SPA use a pair
    /// of `<input type="time">`, which emits precisely this format.
    /// `end` earlier than `start` is legal and wraps midnight; that is the
    /// default case, not an edge case.
    pub compute_window_start: String,
    pub compute_window_end: String,
    /// The four opt-in hardening flags (`losos.hardening.*`).
    /// They are settings rather than build-time constants for one reason: this
    /// appliance has no SSH and no shell login, so `modules/overrides.nix` —
    /// the file this struct is the parse of — is the only way to change a
    /// `losos.*` option on a running box. Declared in `options.nix` and absent
    /// here, the four were not merely off by default, they were unreachable,
    /// which made them dead options on every box anyone installed.
    ///
    /// They are four fields rather than one set because each carries a
    /// different and unrelated cost, spelled out in `options.nix`: `AppArmor`
    /// confines less than it appears to, `hardened_malloc` costs throughput,
    /// nosmt halves the core count of a box that transcodes video, and
    /// usbguard can lock out a keyboard attached for console recovery. A
    /// single "harden more" switch would hide all four behind one word.
    ///
    /// `losos.hardening.enable` — the baseline that costs nothing — is
    /// deliberately NOT here. Turning the whole layer off from a web form is
    /// not a setting, and nothing about it needs tuning per box.
    pub hardening_apparmor: Switch,
    pub hardening_malloc: Switch,
    pub hardening_nosmt: Switch,
    pub hardening_usbguard: Switch,
}

impl Default for Settings {
    /// Mirrors the committed `overrides.nix` body, and supplies the per-field
    /// fallback whenever a key is missing from the file being parsed.
    fn default() -> Self {
        Settings {
            sharing_my_storage: Switch::Off,
            sharing_locally: Switch::Off,
            host_name: "losos".to_string(),
            gpu_enable: Switch::Off,
            proxy_enable: Switch::Off,
            cluster_enable: Switch::Off,
            share_compute: Switch::Off,
            lend_enable: Switch::Off,
            compute_window_start: "23:00".to_string(),
            compute_window_end: "07:00".to_string(),
            hardening_apparmor: Switch::Off,
            hardening_malloc: Switch::Off,
            hardening_nosmt: Switch::Off,
            hardening_usbguard: Switch::Off,
        }
    }
}

impl Settings {
    /// The settings response, with the camelCase key names and the exact field
    /// order `schema.json` fixes.
    pub(crate) fn to_json(&self) -> serde_json::Value {
        serde_json::json!({
            "sharingMyStorage": self.sharing_my_storage.on(),
            "sharingLocally": self.sharing_locally.on(),
            "hostName": self.host_name,
            "gpuEnable": self.gpu_enable.on(),
            "proxyEnable": self.proxy_enable.on(),
            "clusterEnable": self.cluster_enable.on(),
            "shareCompute": self.share_compute.on(),
            "computeWindowStart": self.compute_window_start,
            "computeWindowEnd": self.compute_window_end,
            "hardeningApparmor": self.hardening_apparmor.on(),
            "hardeningMalloc": self.hardening_malloc.on(),
            "hardeningNosmt": self.hardening_nosmt.on(),
            "hardeningUsbguard": self.hardening_usbguard.on(),
        })
    }
}

#[cfg(test)]
mod tests;
