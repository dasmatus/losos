//! What one box tells its paired boxes about its Swarm, and what it does
//! about what it hears ([`Offer::plan`]). Every box writes its own offer
//! into the Swarm's hivemind folder ([`super::hive`]). A manager's carries
//! the join tokens; a box in no Swarm writes one without, so the others
//! know it is there.

use super::{Engine, Swarm};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// One box's word about its Swarm, as it rides the folder.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Offer {
    /// The Swarm's id, `None` for a box in no Swarm.
    pub cluster: Option<String>,
    /// The managers' `host:2377` addresses.
    pub managers: Vec<String>,
    pub worker_token: Option<String>,
    pub manager_token: Option<String>,
    /// How many managers of the Swarm are ready.
    pub manager_count: usize,
    /// How many boxes the Swarm has, as its manager counts them.
    #[serde(default)]
    pub nodes: usize,
    /// How many services run in it.
    #[serde(default)]
    pub services: usize,
    /// This box's node id in its Swarm, so a manager can find it.
    #[serde(default)]
    pub node: Option<String>,
    /// The `losos.*` labels this box's node should carry.
    #[serde(default)]
    pub labels: BTreeMap<String, String>,
    /// This box is about to go down: its tasks should move off first.
    #[serde(default)]
    pub drain: bool,
}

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

impl Offer {
    /// The first line of an offer's text: the signature covers it, so a
    /// signed offer never passes for a signed configuration.
    #[must_use]
    pub fn header() -> &'static str {
        "losos swarm join v1"
    }

    /// The managers a Swarm keeps before newcomers join as workers: three
    /// keep the Raft quorum through one box going away.
    #[must_use]
    pub fn managers_wanted() -> usize {
        3
    }

    /// The offer an engine stands for. A manager names its tokens.
    #[must_use]
    pub fn of(engine: &dyn Engine, swarm: &Swarm) -> Self {
        let Swarm::Manager { cluster, join } = swarm else {
            return Self::default();
        };
        let nodes = engine.swarm_nodes().unwrap_or_default();
        // A count that cannot be read counts as busy: such a Swarm never moves.
        let services = engine.swarm_services().unwrap_or(usize::MAX);
        Self {
            cluster: Some(cluster.clone()),
            managers: join.managers.clone(),
            worker_token: Some(join.worker_token.clone()),
            manager_token: Some(join.manager_token.clone()),
            manager_count: nodes
                .iter()
                .filter(|node| node.role == "manager" && node.status == "ready")
                .count()
                .max(1),
            nodes: nodes.len().max(1),
            services,
            ..Self::default()
        }
    }

    /// The text written to the folder and signed.
    ///
    /// # Errors
    /// Never in practice: the offer is plain data.
    pub fn text(&self) -> anyhow::Result<String> {
        Ok(format!(
            "{}\n{}",
            Self::header(),
            serde_json::to_string(self)?
        ))
    }

    /// An offer read back from its text, `None` when it is not one.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let body = text.trim().strip_prefix(Self::header())?;
        serde_json::from_str(body.trim()).ok()
    }

    /// The tokens and managers to join with, when this offer can be joined.
    fn joinable(&self, as_manager: bool) -> Option<(Vec<String>, String)> {
        let token = if as_manager {
            self.manager_token.as_ref()
        } else {
            self.worker_token.as_ref()
        }?;
        (self.cluster.is_some() && !self.managers.is_empty() && !token.is_empty())
            .then(|| (self.managers.clone(), token.clone()))
    }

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
            let as_manager = offer.manager_count < Self::managers_wanted();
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
        if mine.nodes != 1 || mine.services != 0 {
            return Step::Stay;
        }
        let bigger = heard.iter().filter(|(name, offer)| {
            offer.cluster.is_some()
                && offer.cluster != mine.cluster
                && (offer.nodes > 1 || name.as_str() < own)
        });
        let best = bigger
            .max_by(|left, right| left.1.nodes.cmp(&right.1.nodes).then(right.0.cmp(&left.0)));
        let Some((_, offer)) = best else {
            return Step::Stay;
        };
        let as_manager = offer.manager_count < Self::managers_wanted();
        offer
            .joinable(as_manager)
            .map_or(Step::Stay, |(managers, token)| Step::Move {
                managers,
                token,
                as_manager,
            })
    }
}
