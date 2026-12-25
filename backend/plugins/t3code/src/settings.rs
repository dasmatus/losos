//! What the box is set to run.

/// Why the machine does not run although T3 Code is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Blocked {
    /// The box does not run virtual machines.
    Sharing,
    /// The box is not in the mesh, whose Docker the machine needs.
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

/// The settings, from lososd's environment (`modules/t3code.nix`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Settings {
    enabled: bool,
    blocked: Option<Blocked>,
}

impl Settings {
    /// `LOSOS_T3CODE` and `LOSOS_T3CODE_BLOCKED`.
    #[must_use]
    pub fn read(enabled: Option<&str>, blocked: Option<&str>) -> Self {
        Self {
            enabled: enabled == Some("1"),
            blocked: match blocked {
                Some("sharing") => Some(Blocked::Sharing),
                Some("mesh") => Some(Blocked::Mesh),
                _ => None,
            },
        }
    }

    /// Whether T3 Code is on, blocked or not.
    #[must_use]
    pub fn enabled(self) -> bool {
        self.enabled
    }

    #[must_use]
    pub fn blocked(self) -> Option<Blocked> {
        self.blocked
    }

    /// Whether the machine is meant to be up.
    #[must_use]
    pub fn runs(self) -> bool {
        self.enabled && self.blocked.is_none()
    }
}
