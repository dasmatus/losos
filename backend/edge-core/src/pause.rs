//! Pausing: a box that shares through an edge and then finds none for
//! `losos.edgeGateway.pauseSharingAfter` seconds turns sharing off by itself,
//! and on again once one answers. Only a pause it made itself is undone.

use crate::Wait;

/// Since when the scans have answered one way, kept by the scanner thread
/// between scans. Both start empty, so a daemon restart counts again from
/// its first scan.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct OutageClock {
    unreachable_since: Option<u64>,
    reachable_since: Option<u64>,
}

/// What the box's sharing looks like to [`OutageClock::step`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, losos_fields::Fields)]
#[fields(set(edge_seen, rebuild), build)]
pub struct SharingNow {
    /// `losos.sharingMyStorage` in `overrides.nix`.
    on: bool,
    /// The box paused sharing itself and has not undone it yet.
    paused: bool,
    /// An edge has answered at least once since sharing was turned on. A box
    /// that never reached one is never paused: there is no outage.
    edge_seen: bool,
    /// Whether a rebuild is running: nothing is written over one.
    rebuild: RebuildNow,
}

/// Whether a rebuild is running as the scanner looks at sharing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RebuildNow {
    Idle,
    Running,
}

/// What the scanner does about sharing after a scan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SharingStep {
    Nothing,
    /// Sharing is on and an edge answered: remember that one did.
    SeenEdge,
    /// No edge for too long: turn sharing off and remember it was us.
    Pause,
    /// An edge is back: turn sharing on again.
    Resume,
    /// The owner switched sharing on during the pause: it is theirs again.
    Forget,
}

impl OutageClock {
    /// Take one scan's answer at `now` (Unix seconds).
    pub fn observe(&mut self, reachable: bool, now: u64) {
        if reachable {
            self.unreachable_since = None;
            self.reachable_since.get_or_insert(now);
        } else {
            self.reachable_since = None;
            self.unreachable_since.get_or_insert(now);
        }
    }

    fn unreachable_for(&self, now: u64) -> Option<u64> {
        self.unreachable_since
            .map(|since| now.saturating_sub(since))
    }

    fn reachable_for(&self, now: u64) -> Option<u64> {
        self.reachable_since.map(|since| now.saturating_sub(since))
    }

    /// The rule, with `pause_after` 0 meaning never pause. Call it after
    /// [`OutageClock::observe`].
    #[must_use]
    pub fn step(&self, sharing: SharingNow, now: u64, pause_after: u64) -> SharingStep {
        if sharing.paused && sharing.on {
            return SharingStep::Forget;
        }
        if sharing.rebuild == RebuildNow::Running {
            return SharingStep::Nothing;
        }
        if sharing.paused {
            return match self.reachable_for(now) {
                Some(up) if up >= Wait::Resume.secs() => SharingStep::Resume,
                _ => SharingStep::Nothing,
            };
        }
        if !sharing.on {
            return SharingStep::Nothing;
        }
        if self.reachable_for(now).is_some() {
            return if sharing.edge_seen {
                SharingStep::Nothing
            } else {
                SharingStep::SeenEdge
            };
        }
        match self.unreachable_for(now) {
            Some(down) if pause_after > 0 && sharing.edge_seen && down >= pause_after => {
                SharingStep::Pause
            }
            _ => SharingStep::Nothing,
        }
    }
}
