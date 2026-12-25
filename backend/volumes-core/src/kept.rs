//! One volume as the mesh keeps it: where its copies are, and whether they
//! have every write.

use alloc::collections::BTreeMap;
use alloc::string::{String, ToString as _};
use alloc::vec::Vec;

use serde::Serialize;

use crate::block::Version;
use crate::record::Record;
use crate::state::State;

/// How safe a volume is, the worst last.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Health {
    /// Every copy has every write.
    Ready,
    /// A majority answers, so nothing is lost and writes go on.
    Degraded,
    /// Too few copies are in reach: writes wait.
    Stalled,
}

/// One volume and its copies.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, losos_fields::Fields)]
#[fields(get(name, account, current), copy(state))]
#[serde(rename_all = "camelCase")]
pub struct Kept {
    name: String,
    account: String,
    size: u64,
    boxes: Vec<String>,
    /// The boxes whose copy has every write an app was told is safe.
    current: Vec<String>,
    mounted_on: Option<String>,
    state: Health,
}

impl Kept {
    /// A volume whose copies were `before` and then, a moment later, `now`:
    /// a copy a flush behind has caught up by then.
    #[must_use]
    pub fn read(
        record: &Record,
        before: &BTreeMap<String, State>,
        now: &BTreeMap<String, State>,
    ) -> Self {
        let mut versions: Vec<Version> =
            before.values().map(super::state::State::version).collect();
        versions.sort_unstable_by(|one, two| two.cmp(one));
        // A flush returned once a majority had it. A copy that did not
        // answer may be one of them, so each lowers how many must be seen.
        let silent = record.boxes().len().saturating_sub(versions.len());
        let seen = record.majority().saturating_sub(silent).max(1);
        let safe = versions.get(seen - 1).copied();
        let current: Vec<String> = now
            .iter()
            .filter(|(_, copy)| safe.is_some_and(|safe| copy.version() >= safe))
            .map(|(name, _)| name.clone())
            .collect();
        let state = if current.len() == record.boxes().len() {
            Health::Ready
        } else if now.len() >= record.majority() {
            Health::Degraded
        } else {
            Health::Stalled
        };
        let newest = now.values().max_by_key(|copy| copy.epoch());
        let (account, name) = record.name().split_once('.').unwrap_or(("", record.name()));
        Self {
            name: name.to_string(),
            account: account.to_string(),
            size: record.bytes(),
            boxes: record.boxes().clone(),
            current,
            mounted_on: newest.and_then(|copy| copy.writer().clone()),
            state,
        }
    }
}

#[cfg(test)]
mod tests;
