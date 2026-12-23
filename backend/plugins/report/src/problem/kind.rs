//! The kinds of problem a box tells apart, and their names on the wire.

/// What went wrong.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// A unit ended in a failed result.
    Failed,
    /// A process ended on a signal that means a bug: SEGV, ABRT, BUS, ILL,
    /// FPE, SYS or TRAP.
    Crashed,
    /// The kernel killed a process because memory ran out.
    OutOfMemory,
    /// Nothing on the box ran for minutes, and systemd took services for hung.
    StoodStill,
}

impl Kind {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::Failed => "failed",
            Kind::Crashed => "crashed",
            Kind::OutOfMemory => "out-of-memory",
            Kind::StoodStill => "stood-still",
        }
    }

    #[must_use]
    pub fn parse(name: &str) -> Option<Kind> {
        match name {
            "failed" => Some(Kind::Failed),
            "crashed" => Some(Kind::Crashed),
            "out-of-memory" => Some(Kind::OutOfMemory),
            "stood-still" => Some(Kind::StoodStill),
            _ => None,
        }
    }
}
