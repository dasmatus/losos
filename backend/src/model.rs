//! Domain types and their JSON encodings.
//!
//! Every shape here is a wire contract consumed by the admin SPA, the VM tests
//! and `losos-ctl`'s stdout; `backend/schema.json` is the specification and
//! field order is significant. The decoding side is deliberately lenient in two
//! places (see [`State`]) because a corrupt state file must degrade to a fresh
//! appliance rather than take the admin UI down with it.

use serde::{Deserialize, Serialize};

/// Sharing posture. `local` keeps storage private; `mesh` contributes it to the
/// Longhorn pool on the edge's rke2 cluster (and is the sole source of truth
/// for `sharingMyStorage`). It used to mean the Tahoe-LAFS grid; Tahoe is gone,
/// but the two wire spellings are unchanged because `state.json` files, the VM
/// tests and the admin SPA all carry them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Local,
    Mesh,
}

impl Mode {
    /// The wire spelling (`"local"` / `"mesh"`).
    pub fn as_str(self) -> &'static str {
        match self {
            Mode::Local => "local",
            Mode::Mesh => "mesh",
        }
    }

    /// Exact-match parse; anything else is `None`. Callers at every transport
    /// boundary reject `None` with the message
    /// `mode must be 'local' or 'mesh'`.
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
    pub fn as_str(self) -> &'static str {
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
    /// An edge has answered since sharing was last turned on. Only then can
    /// an outage pause sharing.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub sharing_edge_seen: bool,
    /// The same as `sharing_paused_at`, for `losos.sharingLocally`: when the
    /// box turned sharing with its local edge gateways off because none answered.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub local_sharing_paused_at: Option<u64>,
    /// A local edge gateway has answered since `losos.sharingLocally` was last
    /// turned on.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub local_sharing_edge_seen: bool,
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
            sharing_edge_seen: false,
            local_sharing_paused_at: None,
            local_sharing_edge_seen: false,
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
    pub sharing_my_storage: bool,
    /// `losos.sharingLocally`: share as `kindashared`, with the local
    /// gateways of this box's own network only.
    pub sharing_locally: bool,
    pub host_name: String,
    pub gpu_enable: bool,
    pub proxy_enable: bool,
    pub cluster_enable: bool,
    pub share_compute: bool,
    /// The nightly compute window, as two separate `HH:MM` fields rather than
    /// one `"23:00-07:00"` range. `options.nix` declares
    /// `losos.cluster.computeWindow.start` and `.end` as two options, and
    /// [`crate::overrides::lookup_nix`] reads exactly one `losos.<key> =
    /// <value>;` per line — a single combined key would need a second parser
    /// and a second validator to buy nothing. It also lets the SPA use a pair
    /// of `<input type="time">`, which emits precisely this format.
    ///
    /// `end` earlier than `start` is legal and wraps midnight; that is the
    /// default case, not an edge case.
    pub compute_window_start: String,
    pub compute_window_end: String,
    /// The four opt-in hardening flags (`losos.hardening.*`).
    ///
    /// They are settings rather than build-time constants for one reason: this
    /// appliance has no SSH and no shell login, so `modules/overrides.nix` —
    /// the file this struct is the parse of — is the only way to change a
    /// `losos.*` option on a running box. Declared in `options.nix` and absent
    /// here, the four were not merely off by default, they were unreachable,
    /// which made them dead options on every box anyone installed.
    ///
    /// They are four fields rather than one set because each carries a
    /// different and unrelated cost, spelled out in `options.nix`: AppArmor
    /// confines less than it appears to, hardened_malloc costs throughput,
    /// nosmt halves the core count of a box that transcodes video, and
    /// usbguard can lock out a keyboard attached for console recovery. A
    /// single "harden more" switch would hide all four behind one word.
    ///
    /// `losos.hardening.enable` — the baseline that costs nothing — is
    /// deliberately NOT here. Turning the whole layer off from a web form is
    /// not a setting, and nothing about it needs tuning per box.
    pub hardening_apparmor: bool,
    pub hardening_malloc: bool,
    pub hardening_nosmt: bool,
    pub hardening_usbguard: bool,
}

impl Default for Settings {
    /// Mirrors the committed `overrides.nix` body, and supplies the per-field
    /// fallback whenever a key is missing from the file being parsed.
    fn default() -> Self {
        Settings {
            sharing_my_storage: false,
            sharing_locally: false,
            host_name: "losos".to_string(),
            gpu_enable: false,
            proxy_enable: false,
            cluster_enable: false,
            share_compute: false,
            compute_window_start: "23:00".to_string(),
            compute_window_end: "07:00".to_string(),
            hardening_apparmor: false,
            hardening_malloc: false,
            hardening_nosmt: false,
            hardening_usbguard: false,
        }
    }
}

impl Settings {
    /// The settings response, with the camelCase key names and the exact field
    /// order `schema.json` fixes.
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!({
            "sharingMyStorage": self.sharing_my_storage,
            "sharingLocally": self.sharing_locally,
            "hostName": self.host_name,
            "gpuEnable": self.gpu_enable,
            "proxyEnable": self.proxy_enable,
            "clusterEnable": self.cluster_enable,
            "shareCompute": self.share_compute,
            "computeWindowStart": self.compute_window_start,
            "computeWindowEnd": self.compute_window_end,
            "hardeningApparmor": self.hardening_apparmor,
            "hardeningMalloc": self.hardening_malloc,
            "hardeningNosmt": self.hardening_nosmt,
            "hardeningUsbguard": self.hardening_usbguard,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mode_round_trips_and_rejects_junk() {
        assert_eq!(Mode::parse("local"), Some(Mode::Local));
        assert_eq!(Mode::parse("mesh"), Some(Mode::Mesh));
        assert_eq!(Mode::parse("Mesh"), None);
        assert_eq!(Mode::parse(""), None);
        assert_eq!(Mode::Mesh.as_str(), "mesh");
    }

    #[test]
    fn default_state_is_local_not_sharing_no_rebuild() {
        let s = State::default();
        assert_eq!(s.mode, Mode::Local);
        assert!(!s.sharing);
        assert!(s.rebuild.is_none());
    }

    #[test]
    fn state_decode_falls_back_to_local_on_unknown_mode() {
        let s: State = serde_json::from_str(r#"{"mode":"wat","sharing":true}"#).unwrap();
        assert_eq!(s.mode, Mode::Local);
        assert!(s.sharing);
    }

    #[test]
    fn rebuild_decode_defaults_progress_and_message() {
        let r: Rebuild = serde_json::from_str(r#"{"job":"j","state":"building"}"#).unwrap();
        assert_eq!(r.progress, 0);
        assert_eq!(r.message, "");
    }

    #[test]
    fn settings_json_uses_camel_case_keys() {
        let out = Settings::default().to_json().to_string();
        for key in [
            "sharingMyStorage",
            "hostName",
            "gpuEnable",
            "proxyEnable",
            "clusterEnable",
            "shareCompute",
            "computeWindowStart",
            "computeWindowEnd",
            "hardeningApparmor",
            "hardeningMalloc",
            "hardeningNosmt",
            "hardeningUsbguard",
        ] {
            assert!(out.contains(key), "missing {key} in {out}");
        }
        // Legacy internal spellings must never leak onto the wire.
        assert!(!out.contains("aioApachePort"));
        assert!(!out.contains("aioInterfacePort"));
    }
}
