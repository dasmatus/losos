//! What a pass does with a locked daemon. The key is
//! [`SwarmLock`](super::super::SwarmLock)'s to give; only when none on this
//! box fits, and another box still offers a Swarm, the box gives up its
//! unreadable copy and joins again, as a box that lost its disk would. So
//! does a box whose join Docker gave up on ([`Unfinished`](super::Unfinished)).

use super::super::{Offer, Step, Swarm, SwarmLock};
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
