//! What the box is set to run.

use crate::Number;

/// Why no copy runs although the runner is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Blocked {
    /// The box does not run virtual machines.
    Sharing,
    /// The box is not in the mesh, whose Docker the copies need.
    Mesh,
}

impl Blocked {
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Sharing => "sharing",
            Self::Mesh => "mesh",
        }
    }
}

/// The runner's settings, from lososd's environment (`modules/t3code.nix`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Settings {
    /// The last copy's number; none while the runner is off.
    last: Option<Number>,
    blocked: Option<Blocked>,
}

impl Settings {
    /// `LOSOS_T3CODE_MACHINES` and `LOSOS_T3CODE_BLOCKED`.
    #[must_use]
    pub fn read(machines: Option<&str>, blocked: Option<&str>) -> Self {
        Self {
            last: machines.and_then(Number::parse),
            blocked: match blocked {
                Some("sharing") => Some(Blocked::Sharing),
                Some("mesh") => Some(Blocked::Mesh),
                _ => None,
            },
        }
    }

    #[must_use]
    pub fn last(self) -> Option<Number> {
        self.last
    }

    #[must_use]
    pub fn blocked(self) -> Option<Blocked> {
        self.blocked
    }

    /// Whether the box is set to run copy `number`, blocked or not.
    #[must_use]
    pub fn runs(self, number: Number) -> bool {
        self.last.is_some_and(|last| number <= last)
    }
}
