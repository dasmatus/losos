//! The fake's switches, each a way its world misbehaves or a state the
//! commands observe, kept in one set rather than as a row of bools.

use std::collections::BTreeSet;

use super::FakeLosos;

/// One switch of the fake world; on while it is in [`FakeLosos::quirks`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Quirk {
    /// A browse for an edge gateway is in flight (`GET /api/edge`
    /// `discovery.state = searching` while nothing has answered).
    EdgeScanning,
    /// Stands in for `losos.edgeless`: the fake does not read the env.
    Edgeless,
    /// The fake LosOS Repos does not answer fetches and pushes.
    AppRemoteDown,
    /// The working tree has changes a commit would pick up. Set by
    /// `write_overrides`, cleared by `config_commit`.
    Dirty,
    /// Model a remote that cannot be reached.
    FetchFails,
    /// Model a configuration repository that has stopped being one (a
    /// corrupted `.git`); `config_commit` errors until `config_repair` runs.
    Broken,
    /// Files outside the box's own were changed since the mark.
    EditedOutside,
    /// Model a mirror that cannot be reached.
    MeshDown,
}

impl FakeLosos {
    /// Whether `quirk` is on.
    #[must_use]
    pub fn quirk(&self, quirk: Quirk) -> bool {
        self.quirks.contains(&quirk)
    }

    /// Turns `quirk` on or off.
    pub fn set_quirk(&mut self, quirk: Quirk, on: bool) {
        if on {
            self.quirks.insert(quirk);
        } else {
            self.quirks.remove(&quirk);
        }
    }

    /// No switch on: the happy world.
    pub(crate) fn no_quirks() -> BTreeSet<Quirk> {
        BTreeSet::new()
    }
}
