//! What the box remembers between restarts of lososd.

use super::{EdgeSeen, Mode, Rebuild};
use alloc::string::String;
use serde::{Deserialize, Deserializer, Serialize};

/// The persisted state at `$LOSOS_STATE_DIR/state.json`.
///
/// Decoding is lenient so that a corrupt file reads as a fresh box and never
/// takes the admin UI down: an unknown `mode` is [`Mode::Local`], and lososd
/// takes [`State::default`] for a file that does not parse at all.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(
    get(
        sharing,
        rebuild,
        claimed,
        backup_job,
        erase,
        owner,
        managed_by,
        sharing_paused_at,
        local_sharing_paused_at,
        host_name_chosen,
        host_name_redrawn_at
    ),
    copy(mode, edge_seen),
    set(
        mode,
        sharing,
        rebuild,
        claimed,
        backup_job,
        erase,
        owner,
        managed_by,
        sharing_paused_at,
        local_sharing_paused_at,
        host_name_chosen,
        host_name_redrawn_at
    ),
    edit(rebuild, backup_job, edge_seen),
    with(rebuild, claimed, backup_job, owner, host_name_chosen),
    take(rebuild, owner, managed_by),
    build
)]
pub struct State {
    /// The sharing posture.
    #[serde(deserialize_with = "Mode::lenient")]
    mode: Mode,
    /// Whether storage sharing is on.
    sharing: bool,
    /// The last or current rebuild.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    rebuild: Option<Rebuild>,
    /// Whether an owner has claimed this box. While false, the one-shot
    /// claim route (`POST /api/setup/claim`) is open; only an erase or a
    /// reinstall opens it again. A file that lacks the field or says `false`
    /// still reads as claimed: only a box with an owner ever writes one.
    #[serde(
        default = "State::claimed_when_absent",
        deserialize_with = "State::claimed_when_on_disk"
    )]
    claimed: bool,
    /// The last or current backup or restore (`crate::backup`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    backup_job: Option<crate::backup::Job>,
    /// A full erase under way (`crate::erase`). The file this lives in is
    /// itself erased at the end, which is how a finished erase clears it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    erase: Option<crate::erase::Erase>,
    /// The sign-in name (lososd's `people`) of the person who claimed the box
    /// and so owns its LosOS Cloud account: their password changes change
    /// that account's too.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    owner: Option<String>,
    /// The registrar URL of the company edge the owner let manage this box's
    /// LosOS Cloud, LosOS Repos and app settings (lososd's `edge::Manager::active`).
    /// `None`, the default, is nobody.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    managed_by: Option<String>,
    /// When (Unix seconds) the box turned sharing off by itself because no
    /// edge answered (lososd's `edge::OutageClock::step`). `None` when it did not,
    /// or once it turned sharing back on or the owner switched it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    sharing_paused_at: Option<u64>,
    /// Whether an edge answered since each kind of sharing was turned on.
    #[serde(flatten)]
    edge_seen: EdgeSeen,
    /// The same as `sharing_paused_at`, for `losos.sharingLocally`: when the
    /// box turned sharing with its local edge gateways off because none answered.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    local_sharing_paused_at: Option<u64>,
    /// An admin set `losos.hostName`: the box never draws its name again
    /// (lososd's `host_name::clash`), even one that looks picked.
    #[serde(default, skip_serializing_if = "core::ops::Not::not")]
    host_name_chosen: bool,
    /// When the box last drew its name again on a clash (unix seconds): at
    /// most one a day, so a device answering for every name cannot keep the
    /// box rebuilding (lososd's `host_name::clash`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    host_name_redrawn_at: Option<u64>,
}

impl Default for State {
    /// What a fresh or unreadable box reports: `local`, not sharing, no
    /// rebuild, not claimed. A factory reset does not write this whole
    /// value: it keeps `claimed`, or the claim route would open to the next
    /// person on the network.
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

impl State {
    /// See [`State::claimed`]: a state file without the field predates it.
    fn claimed_when_absent() -> bool {
        true
    }

    /// See [`State::claimed`]: whatever the file holds, a file means claimed.
    fn claimed_when_on_disk<'de, D>(input: D) -> Result<bool, D::Error>
    where
        D: Deserializer<'de>,
    {
        bool::deserialize(input).map(|_| true)
    }
}
