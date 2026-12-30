//! Which Swarm comes first on a box that shares with its network: the one of
//! an edge gateway there, which `losos-swarm-gateway` joins, or the boxes'
//! own ([`Offer::plan`](crate::Offer::plan)).

use crate::{Step, Swarm};

/// What the box knows of a gateway's Swarm.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gateway {
    /// One takes this box in, and the box belongs in it.
    Here,
    /// None does: the boxes make their own.
    Nowhere,
    /// Nobody has looked yet.
    Asking,
}

impl Gateway {
    /// How long a box waits for the first look. A gateway answers within a
    /// scan or two; a box that cannot look at all goes on without one.
    #[must_use]
    pub fn patience_secs() -> i64 {
        600
    }

    /// Read what `losos-swarm-gateway` wrote, `None` while it has written
    /// nothing, on a lososd that has waited this long.
    #[must_use]
    pub fn read(text: Option<&str>, waited_secs: i64) -> Self {
        match text.map(str::trim) {
            Some("here") => Self::Here,
            None if waited_secs < Self::patience_secs() => Self::Asking,
            _ => Self::Nowhere,
        }
    }

    /// The step a box at `swarm` takes, given what its plan says. The box
    /// leaves the choice to the gateway's side until that has said no, but
    /// one that is among other boxes already goes on as it is.
    #[must_use]
    pub fn allow(self, step: Step, swarm: &Swarm) -> Step {
        let starts = matches!(swarm, Swarm::Alone) || matches!(step, Step::Move { .. });
        if self == Self::Nowhere || !starts {
            step
        } else {
            Step::Stay
        }
    }

    /// What the log says of a box in no Swarm.
    #[must_use]
    pub fn said(self) -> &'static str {
        match self {
            Self::Here => "the edge gateway's Swarm takes this box in",
            Self::Nowhere => "in no Swarm",
            Self::Asking => "looking for an edge gateway with a Swarm",
        }
    }
}
