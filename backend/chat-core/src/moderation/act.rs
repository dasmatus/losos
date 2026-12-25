//! What a moderator does with a report, and whether they may.

use super::{App, Reason, Refused, Report, State};

/// What a moderator does with a report.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Act {
    Hide,
    Release,
    Dismiss,
    Resolve,
}

impl Act {
    #[must_use]
    pub fn parse(text: &str) -> Option<Act> {
        match text {
            "hide" => Some(Act::Hide),
            "release" => Some(Act::Release),
            "dismiss" => Some(Act::Dismiss),
            "resolve" => Some(Act::Resolve),
            _ => None,
        }
    }

    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Act::Hide => "hide",
            Act::Release => "release",
            Act::Dismiss => "dismiss",
            Act::Resolve => "resolve",
        }
    }

    /// Where a report stands once this is done to it.
    pub(super) fn leaves(self) -> State {
        match self {
            Act::Hide => State::Hidden,
            Act::Release | Act::Resolve => State::Resolved,
            Act::Dismiss => State::Dismissed,
        }
    }

    /// Whether this may be done to `report` at all.
    ///
    /// # Errors
    /// When it may not, saying why.
    pub fn check(self, report: &Report) -> Result<(), Refused> {
        // A child's report is hidden without opening where the app can hide
        // it, and otherwise only closed once it has gone to the police; it is
        // never dismissed, and held mail of that kind is never let go.
        let child = report.reason() == Reason::Child;
        let why = match (report.state(), self) {
            (State::Hidden, Act::Release) if report.app() == App::Mail && !child => return Ok(()),
            (_, Act::Release) => "only held mail can be let go",
            (State::Open, Act::Hide) if report.app().can_hide() => return Ok(()),
            (State::Open, Act::Hide) => "this app cannot hide things from here yet",
            (State::Open, Act::Resolve) if child && report.app().can_hide() => {
                "hide it without opening it"
            }
            (State::Open, Act::Dismiss) if child => {
                "a report of a child being harmed is never dismissed"
            }
            (State::Open, _) => return Ok(()),
            _ => "this report is closed",
        };
        Err(Refused::new(409, why))
    }
}
