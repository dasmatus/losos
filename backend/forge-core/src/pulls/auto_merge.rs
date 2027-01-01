//! When a pull request that merges by itself does so.

use super::MergeStyle;
use crate::records::Stage;
use losos_states::State;
use serde::Serialize;

/// What it still waits for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Wait {
    /// Its author calls it a draft.
    Draft,
    /// The two branches conflict, or one is gone.
    Conflict,
    /// It is to fast-forward, and the base has commits it lacks.
    Behind,
    /// A reviewer asks for changes.
    Changes,
    /// A check on its head has not passed.
    Checks,
}

/// How the head stands to the base.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fit {
    /// They conflict, or one of them is gone.
    Conflicts,
    /// The merge git tried went through.
    Merges,
    /// It did, and the head contains the base.
    FastForwards,
}

impl Fit {
    #[must_use]
    pub const fn of(mergeable: bool, fast_forward: bool) -> Fit {
        match (mergeable, fast_forward) {
            (false, _) => Fit::Conflicts,
            (true, false) => Fit::Merges,
            (true, true) => Fit::FastForwards,
        }
    }
}

/// Everything the decision is made from, as it is at this moment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, losos_fields::Fields)]
#[fields(build, with)]
pub struct Readiness<'a> {
    stage: Stage,
    fit: Fit,
    style: MergeStyle,
    changes_wanted: bool,
    /// The commit before this one had checks, so this one gets its own.
    checks_due: bool,
    /// The state of each check on the head.
    checks: &'a [State],
}

impl Readiness<'_> {
    /// The first thing it waits for; `None` when it merges now.
    #[must_use]
    pub fn waits_for(&self) -> Option<Wait> {
        if self.stage == Stage::Draft {
            Some(Wait::Draft)
        } else if self.fit == Fit::Conflicts {
            Some(Wait::Conflict)
        } else if self.style == MergeStyle::FastForward && self.fit != Fit::FastForwards {
            Some(Wait::Behind)
        } else if self.changes_wanted {
            Some(Wait::Changes)
        } else if self.unchecked() {
            Some(Wait::Checks)
        } else {
            None
        }
    }

    /// Whether a check has not passed, or none has begun where some are due.
    fn unchecked(&self) -> bool {
        if self.checks.is_empty() {
            return self.checks_due;
        }
        !self.checks.iter().copied().all(Self::passed)
    }

    /// Whether a check ended well or was not needed. One that was cancelled
    /// said nothing.
    fn passed(check: State) -> bool {
        matches!(check, State::Success | State::Warning | State::Skipped)
    }
}
