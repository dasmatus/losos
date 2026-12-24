//! One volume as the mesh keeps it: where its copies are, and whether they
//! have every write.

use std::collections::BTreeMap;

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
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Kept {
    pub name: String,
    pub account: String,
    pub size: u64,
    pub boxes: Vec<String>,
    /// The boxes whose copy has every write an app was told is safe.
    pub current: Vec<String>,
    pub mounted_on: Option<String>,
    pub state: Health,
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
        let mut versions: Vec<Version> = before.values().map(|copy| copy.version).collect();
        versions.sort_unstable_by(|one, two| two.cmp(one));
        // A flush returned once a majority had it. A copy that did not
        // answer may be one of them, so each lowers how many must be seen.
        let silent = record.boxes.len().saturating_sub(versions.len());
        let seen = record.majority().saturating_sub(silent).max(1);
        let safe = versions.get(seen - 1).copied();
        let current: Vec<String> = now
            .iter()
            .filter(|(_, copy)| safe.is_some_and(|safe| copy.version >= safe))
            .map(|(name, _)| name.clone())
            .collect();
        let state = if current.len() == record.boxes.len() {
            Health::Ready
        } else if now.len() >= record.majority() {
            Health::Degraded
        } else {
            Health::Stalled
        };
        let newest = now.values().max_by_key(|copy| copy.epoch);
        let (account, name) = record.name.split_once('.').unwrap_or(("", &record.name));
        Self {
            name: name.to_string(),
            account: account.to_string(),
            size: record.bytes(),
            boxes: record.boxes.clone(),
            current,
            mounted_on: newest.and_then(|copy| copy.writer.clone()),
            state,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::{Health, Kept};
    use crate::block::Version;
    use crate::record::Record;
    use crate::state::State;

    fn record() -> Record {
        Record {
            name: "mesh.my.db".into(),
            id: "a1".into(),
            blocks: 16,
            boxes: ["alpha", "beta", "gamma"].map(String::from).to_vec(),
        }
    }

    fn copies(told: &[(&str, i64)]) -> BTreeMap<String, State> {
        let copy = |(name, version): &(&str, i64)| {
            let state = State {
                record: record(),
                version: Version(*version),
                epoch: 1,
                promised: "alpha".into(),
                writer: Some("alpha".into()),
            };
            ((*name).to_string(), state)
        };
        told.iter().map(copy).collect()
    }

    #[test]
    fn a_volume_is_as_safe_as_its_copies() {
        let read = |told: &[(&str, i64)]| Kept::read(&record(), &copies(told), &copies(told));
        let whole = read(&[("alpha", 9), ("beta", 9), ("gamma", 9)]);
        assert_eq!(whole.state, Health::Ready);
        assert_eq!((&*whole.account, &*whole.name), ("mesh", "my.db"));
        assert_eq!(
            (whole.size, whole.mounted_on.as_deref()),
            (65536, Some("alpha"))
        );

        let behind = read(&[("alpha", 9), ("beta", 9), ("gamma", 4)]);
        assert_eq!(behind.state, Health::Degraded);
        assert_eq!(behind.current, ["alpha", "beta"]);
        assert_eq!(read(&[("alpha", 9), ("gamma", 9)]).state, Health::Degraded);
        assert_eq!(read(&[("gamma", 9)]).state, Health::Stalled);
        assert_eq!(read(&[]).state, Health::Stalled);
    }

    #[test]
    fn a_copy_that_is_behind_never_looks_current() {
        // beta, which is off, may have had version 9 too.
        let told = copies(&[("alpha", 9), ("gamma", 4)]);
        let kept = Kept::read(&record(), &told, &told);
        assert_eq!(kept.current, ["alpha"]);
        assert_eq!(kept.state, Health::Degraded, "two answer, so writes go on");
    }

    #[test]
    fn a_copy_one_flush_late_is_not_behind() {
        let before = copies(&[("alpha", 9), ("beta", 9), ("gamma", 8)]);
        let now = copies(&[("alpha", 12), ("beta", 12), ("gamma", 11)]);
        assert_eq!(Kept::read(&record(), &before, &now).state, Health::Ready);
    }
}
