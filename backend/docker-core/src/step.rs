//! What a box does about the offers it hears: which Swarm it starts, joins
//! or moves to, and what the log says once it is done.

use crate::{LockState, Offer, Swarm};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

/// What a box does after one look at the folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    /// In a Swarm already, or nothing to do yet: just keep the offer fresh.
    Stay,
    /// No Swarm is offered and this box has the lowest name: start one.
    Init,
    /// Join through these managers with this token, as a manager or not.
    Join {
        managers: Vec<String>,
        token: String,
        as_manager: bool,
    },
    /// No Swarm is offered and another box is the one to start it.
    Wait { starter: String },
    /// This box is alone in an empty Swarm of its own and a bigger one is
    /// offered: leave its own, then join that one.
    Move {
        managers: Vec<String>,
        token: String,
        as_manager: bool,
    },
}

impl Step {
    /// What the log says of this step once it is done, having heard this
    /// many boxes and with `advertise` as this box's address.
    #[must_use]
    pub fn said(&self, heard: usize, advertise: &str) -> String {
        match self {
            Self::Stay => format!("in the Swarm ({heard} boxes heard)"),
            Self::Wait { starter } => format!("waiting for {starter} to start the Swarm"),
            Self::Init => format!("started a Swarm, advertising {advertise}"),
            Self::Join {
                managers,
                as_manager,
                ..
            } => Self::joined(managers, *as_manager),
            Self::Move {
                managers,
                as_manager,
                ..
            } => format!(
                "left its own Swarm and {}",
                Self::joined(managers, *as_manager)
            ),
        }
    }

    fn joined(managers: &[String], as_manager: bool) -> String {
        let role = if as_manager { "manager" } else { "worker" };
        format!("joined the Swarm at {} as a {role}", managers.join(","))
    }
}

impl Offer {
    /// What a box named `own`, offering `mine`, does standing at `swarm`,
    /// having heard these fresh, signed offers from the other boxes. A box
    /// in no Swarm joins the lowest-named one offered, or the lowest-named
    /// box of all starts the first. Boxes that each started one before they
    /// heard each other end in one through [`Offer::merge`].
    #[must_use]
    pub fn plan(own: &str, mine: &Self, swarm: &Swarm, heard: &[(String, Self)]) -> Step {
        let mut heard: Vec<&(String, Self)> =
            heard.iter().filter(|(name, _)| name != own).collect();
        heard.sort_by(|left, right| left.0.cmp(&right.0));
        if matches!(swarm, Swarm::Manager { .. }) {
            return Self::merge(own, mine, &heard);
        }
        if !matches!(swarm, Swarm::Alone) {
            return Step::Stay;
        }
        for (_, offer) in &heard {
            let as_manager = offer.manager_count() < Self::managers_wanted();
            if let Some((managers, token)) = offer.joinable(as_manager) {
                return Step::Join {
                    managers,
                    token,
                    as_manager,
                };
            }
        }
        match heard.first() {
            Some((lowest, _)) if lowest.as_str() < own => Step::Wait {
                starter: lowest.clone(),
            },
            _ => Step::Init,
        }
    }

    /// A manager alone in a Swarm with no services moves to another Swarm
    /// that has more boxes, or as many and a lower-named box offering it.
    /// A Swarm with a second box or a service never moves.
    fn merge(own: &str, mine: &Self, heard: &[&(String, Self)]) -> Step {
        if mine.nodes() != 1 || mine.services() != 0 {
            return Step::Stay;
        }
        let bigger = heard.iter().filter(|(name, offer)| {
            offer.cluster().is_some()
                && *offer.cluster() != *mine.cluster()
                && (offer.nodes() > 1 || name.as_str() < own)
        });
        let best = bigger.max_by(|left, right| {
            left.1
                .nodes()
                .cmp(&right.1.nodes())
                .then(right.0.cmp(&left.0))
        });
        let Some((_, offer)) = best else {
            return Step::Stay;
        };
        let as_manager = offer.manager_count() < Self::managers_wanted();
        offer
            .joinable(as_manager)
            .map_or(Step::Stay, |(managers, token)| Step::Move {
                managers,
                token,
                as_manager,
            })
    }

    /// What a locked box does: it joins an offered Swarm afresh once its own
    /// copy is lost. It never starts a new one, so a box on its own stays
    /// locked until its owner lets it leave.
    #[must_use]
    pub fn rescue(own: &str, mine: &Self, lock: LockState, heard: &[(String, Self)]) -> Step {
        if lock != LockState::Lost {
            return Step::Stay;
        }
        Self::rejoin(own, mine, heard)
    }

    /// Leave what this box has of a Swarm and join an offered one afresh, or
    /// stay as it is while no box offers one.
    #[must_use]
    pub fn rejoin(own: &str, mine: &Self, heard: &[(String, Self)]) -> Step {
        match Self::plan(own, mine, &Swarm::Alone, heard) {
            Step::Join {
                managers,
                token,
                as_manager,
            } => Step::Move {
                managers,
                token,
                as_manager,
            },
            _ => Step::Stay,
        }
    }
}
