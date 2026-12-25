//! Where a job runs, and how it is stopped there.

use crate::workflow::Planned;
use alloc::format;
use alloc::string::{String, ToString};
use losos_states::State;

/// Where a job runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Placement<'a> {
    /// This box's own runner.
    Here,
    /// The edge's queue, for any box that lends its runner.
    Mesh,
    /// A LosOS Desktop computer joined to this box.
    Desktop(&'a str),
}

/// How a job that is not over is stopped.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stop {
    /// Its runner hears it on the next report, and ends the job itself.
    Ask,
    /// The edge is told, and the job is over here at once.
    Edge,
    /// Nobody has it yet: it is over at once.
    End,
}

impl<'a> Placement<'a> {
    /// The placement a job's row names. A job that never ran has none.
    #[must_use]
    pub fn read(word: &'a str) -> Option<Placement<'a>> {
        match word {
            "box" => Some(Self::Here),
            "mesh" => Some(Self::Mesh),
            _ => word.strip_prefix("desktop:").map(Self::Desktop),
        }
    }

    /// Its word in the row: `box`, `mesh`, or `desktop:` and the computer
    /// in lower case.
    #[must_use]
    pub fn word(self) -> String {
        match self {
            Self::Here => "box".to_string(),
            Self::Mesh => "mesh".to_string(),
            Self::Desktop(computer) => format!("desktop:{}", computer.to_lowercase()),
        }
    }

    /// Where `planned` has to run. `None`: the mesh may take it. With
    /// `keep_home`, for a private repository that stays home, it may not.
    #[must_use]
    pub fn fixed(planned: &'a Planned, keep_home: bool) -> Option<Placement<'a>> {
        match planned.desktop() {
            Some(computer) => Some(Self::Desktop(computer)),
            None => (planned.self_hosted() || keep_home).then_some(Self::Here),
        }
    }

    /// What the log of a job says while it waits there. The mesh's word
    /// comes from the edge.
    #[must_use]
    pub fn waiting(self, self_hosted: bool) -> Option<String> {
        match self {
            Self::Mesh => None,
            Self::Desktop(computer) => Some(format!(
                "Waiting for the LosOS Desktop computer {computer}.\n"
            )),
            Self::Here if self_hosted => {
                Some("Waiting for this box's runner (runs-on: self-hosted).\n".to_string())
            }
            Self::Here => Some("Waiting for this box's runner.\n".to_string()),
        }
    }

    /// Whether whoever runs the job reports to this box and not to the edge.
    #[must_use]
    pub fn reports_here(self) -> bool {
        matches!(self, Self::Here | Self::Desktop(_))
    }
}

impl Stop {
    /// How to stop a job in `state`, its row placed at `word`.
    #[must_use]
    pub fn of(word: &str, state: State) -> Stop {
        match Placement::read(word) {
            Some(Placement::Mesh) => Stop::Edge,
            Some(Placement::Here | Placement::Desktop(_)) if state == State::Running => Stop::Ask,
            _ => Stop::End,
        }
    }
}
