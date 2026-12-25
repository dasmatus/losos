//! A full erase as data: where it is, and what the box gave up on the way.

use alloc::string::{String, ToString};
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// Where an erase is. The order is `lososd`'s (`backend/src/erase.rs`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Phase {
    BackingUp,
    Waiting,
    Leaving,
    Resetting,
    Restarting,
    Failed,
}

impl Phase {
    /// Whether cancelling is still possible: nothing outside the box, and
    /// nothing on it, has changed yet.
    #[must_use]
    pub fn cancellable(self) -> bool {
        matches!(self, Phase::BackingUp | Phase::Waiting | Phase::Failed)
    }
}

/// What the box gave up outside itself, as counts. Kept past the wipe
/// (`/var/lib/losos-erase`) so the next owner of the box, or the same one,
/// can see it went; counts only, because the domain names belonged to the
/// previous owner.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(
    get(had_edge, domains_removed, listings_closed, left_edge, problems),
    set(had_edge, left_edge, erased_at),
    edit(domains_removed, listings_closed, problems)
)]
#[serde(rename_all = "camelCase")]
pub struct Outside {
    /// Whether an edge was configured at all. When false the counts are 0
    /// because there was nothing to do, not because something failed.
    had_edge: bool,
    domains_removed: u32,
    listings_closed: u32,
    /// Taken off the edge's registry.
    left_edge: bool,
    /// Steps the edge did not confirm, by name (`domains`, `wallet`,
    /// `listings`, `registry`). The erase goes on regardless: the box is going away, and
    /// the owner sees what is left to tidy by hand.
    #[serde(default)]
    problems: Vec<String>,
    /// Unix seconds, set when the erase reached the wipe.
    #[serde(default)]
    erased_at: u64,
}

/// One erase, persisted in `state.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(
    get(backup, deadline, job, outside),
    copy(phase),
    set(phase, deadline, job, message, outside),
    edit(outside),
    build
)]
#[serde(rename_all = "camelCase")]
pub struct Erase {
    phase: Phase,
    /// Whether a backup was asked for.
    backup: bool,
    started_at: u64,
    /// End of the countdown, set when it starts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    deadline: Option<u64>,
    /// The backup job in `backingUp`, the rebuild job in `resetting`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    job: Option<String>,
    #[serde(default)]
    message: String,
    #[serde(default)]
    outside: Outside,
}

impl Erase {
    /// The erase as the browser gets it at `now`: with `secondsLeft` while
    /// the countdown runs, and whether it can still be cancelled.
    #[must_use]
    pub fn view(&self, now: u64) -> Value {
        let mut view = serde_json::to_value(self).unwrap_or(Value::Null);
        if let Some(fields) = view.as_object_mut() {
            if let Some(deadline) = self.deadline {
                fields.insert(
                    "secondsLeft".to_string(),
                    json!(deadline.saturating_sub(now)),
                );
            }
            fields.insert("cancellable".to_string(), json!(self.phase.cancellable()));
        }
        view
    }
}
