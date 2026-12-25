//! What a pass does with a locked daemon. The key is
//! [`SwarmLock`](super::super::SwarmLock)'s to give; only when none on this
//! box fits, and another box still offers a Swarm, the box gives up its
//! unreadable copy and joins again, as a box that lost its disk would. So
//! does a box whose join Docker gave up on ([`Unfinished`](super::Unfinished)).

use super::super::offer::{Offer, Step};
use super::super::{LockState, Swarm, SwarmLock};
use super::HiveSwarm;

impl HiveSwarm {
    /// The step for this pass, a locked or a failed daemon's included.
    pub(super) fn step(
        &self,
        mine: &Offer,
        swarm: &Swarm,
        heard: &[(String, Offer)],
        now: i64,
    ) -> anyhow::Result<Step> {
        if self.unfinished.is_overdue(swarm, now) {
            let step = Offer::rejoin(&self.box_name, mine, heard);
            if step != Step::Stay {
                tracing::warn!("swarm: Docker gave up on the join; joining again");
            }
            return Ok(step);
        }
        if !swarm.is_locked() {
            return Ok(Offer::plan(&self.box_name, mine, swarm, heard));
        }
        let lock = SwarmLock::of_mesh();
        let found = lock.settle(lock.open()?)?;
        let step = Offer::rescue(&self.box_name, mine, found, heard);
        if step != Step::Stay {
            tracing::warn!("swarm: no key on this box opens its Swarm; joining it again");
        }
        Ok(step)
    }
}

impl Offer {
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
