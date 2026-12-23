//! This box's node in the Swarm: the labels and drain wish its offer
//! carries, and what a manager does with everyone's. A box that is going
//! down asks for a drain by the file [`HiveSwarm::drain_asked`]; once no
//! Swarm task runs on it any more, lososd writes the second file, which
//! the shutdown unit in `modules/swarm-drain.nix` waits for.

use super::super::tend::NodeWish;
use super::super::{Offer, Swarm};
use super::HiveSwarm;

impl HiveSwarm {
    /// Written by the shutdown unit when the box is about to go down.
    fn drain_asked() -> &'static str {
        "/run/losos/swarm-drain"
    }

    /// Written here once the asked drain is done.
    fn drain_done() -> &'static str {
        "/run/losos/swarm-drained"
    }

    /// The variable `modules/autoprovision.nix` sets to `1` on a box that
    /// shares its storage, so shared work is placed only there.
    fn sharing_var() -> &'static str {
        "LOSOS_SWARM_SHARING"
    }

    /// This box's offer, with its node id, labels and drain wish.
    pub(super) fn own_offer(&self, swarm: &Swarm) -> Offer {
        let mut mine = Offer::of(&self.engine, swarm);
        mine.drain = std::path::Path::new(Self::drain_asked()).exists();
        if matches!(swarm, Swarm::Alone) {
            return mine;
        }
        let (node, kvm) = self.engine.node_facts().unwrap_or((None, false));
        let sharing = std::env::var(Self::sharing_var()).is_ok_and(|value| value == "1");
        mine.node = node;
        mine.labels = [
            ("losos.box", self.box_name.clone()),
            ("losos.kvm", kvm.to_string()),
            ("losos.sharing", sharing.to_string()),
        ]
        .into_iter()
        .map(|(key, value)| (key.to_owned(), value))
        .collect();
        mine
    }

    /// After the offers are read: a manager brings every node in line with
    /// its box's offer, their leader keeps three managers, and a box that asked for a
    /// drain says when it is done.
    pub(super) fn tend_nodes(&self, swarm: &Swarm, mine: &Offer, heard: &[(String, Offer)]) {
        if matches!(swarm, Swarm::Manager { .. }) {
            let wishes = NodeWish::from_offers(mine, heard);
            if let Err(e) = self.engine.tend(&wishes) {
                tracing::warn!(error = ?e, "swarm: a node could not be updated");
            }
            if let Err(e) = self.engine.keep_managers(mine.node.as_deref(), &wishes) {
                tracing::warn!(error = ?e, "swarm: a worker could not be promoted");
            }
        }
        if !mine.drain || std::path::Path::new(Self::drain_done()).exists() {
            return;
        }
        if self.engine.tasks_here().is_ok_and(|tasks| tasks == 0) {
            if let Err(e) = std::fs::write(Self::drain_done(), "") {
                tracing::warn!(error = ?e, "swarm: could not mark the drain done");
            }
            tracing::info!("swarm: drained, no task runs here any more");
        }
    }
}
