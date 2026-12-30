//! What one box tells its paired boxes about its Swarm, and what it does
//! about what it hears ([`Offer::plan`]). Every box writes its own offer
//! into the Swarm's hivemind folder. A manager's carries
//! the join tokens; a box in no Swarm writes one without, so the others
//! know it is there.

use crate::{NodeFacts, Swarm, SwarmNode};
use alloc::borrow::ToOwned as _;
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString as _};
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

/// One box's word about its Swarm, as it rides the folder.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(
    get(cluster, manager_count, nodes, services, node, labels, drain),
    set(drain),
    edit(labels),
    with
)]
#[serde(rename_all = "camelCase")]
pub struct Offer {
    /// The Swarm's id, `None` for a box in no Swarm.
    cluster: Option<String>,
    /// The managers' `host:2377` addresses.
    managers: Vec<String>,
    worker_token: Option<String>,
    manager_token: Option<String>,
    /// How many managers of the Swarm are ready.
    manager_count: usize,
    /// How many boxes the Swarm has, as its manager counts them.
    #[serde(default)]
    nodes: usize,
    /// How many services run in it.
    #[serde(default)]
    services: usize,
    /// This box's node id in its Swarm, so a manager can find it.
    #[serde(default)]
    node: Option<String>,
    /// The `losos.*` labels this box's node should carry.
    #[serde(default)]
    labels: BTreeMap<String, String>,
    /// This box is about to go down: its tasks should move off first.
    #[serde(default)]
    drain: bool,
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

    /// How long an offer counts after it was signed: boxes write theirs
    /// every pass, so an older one is from a box that went away.
    #[must_use]
    pub fn is_fresh(signed_at: i64, now: i64) -> bool {
        signed_at >= now - 180
    }

    /// The offer of a box standing at `swarm`. A manager names its tokens and
    /// says how many nodes it sees and how many services it runs; a count
    /// that could not be read counts as busy, so such a Swarm never moves.
    #[must_use]
    pub fn of(swarm: &Swarm, nodes: &[SwarmNode], services: Option<usize>) -> Self {
        let Swarm::Manager { cluster, join } = swarm else {
            return Self::default();
        };
        Self {
            cluster: Some(cluster.clone()),
            managers: join.managers().clone(),
            worker_token: Some(join.worker_token().clone()),
            manager_token: Some(join.manager_token().clone()),
            manager_count: nodes
                .iter()
                .filter(|node| {
                    *node.role() == "manager" && *node.status() == losos_states::State::Ready
                })
                .count()
                .max(1),
            nodes: nodes.len().max(1),
            services: services.unwrap_or(usize::MAX),
            ..Self::default()
        }
    }

    /// Name this box's node, and say of it what places work there.
    pub fn describe(&mut self, facts: &NodeFacts, sharing: bool) {
        self.node.clone_from(facts.node());
        self.labels = [
            ("losos.kvm", facts.kvm().to_string()),
            ("losos.sharing", sharing.to_string()),
        ]
        .into_iter()
        .map(|(key, value)| (key.to_owned(), value))
        .collect();
    }

    /// The text written to the folder and signed.
    ///
    /// # Errors
    /// Never in practice: the offer is plain data.
    pub fn text(&self) -> Result<String, serde_json::Error> {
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

    /// The offer as this box says it to a paired one: its name, then the text.
    ///
    /// # Errors
    /// Never in practice: the offer is plain data.
    pub fn word(&self, own: &str) -> Result<String, serde_json::Error> {
        Ok(format!("{own}\n{}", self.text()?))
    }

    /// A paired box's word read back: the name it gives
    /// itself, which the caller checks, and its offer.
    #[must_use]
    pub fn heard(word: &str) -> Option<(String, Self)> {
        let (name, text) = word.split_once('\n')?;
        Some((name.to_owned(), Self::parse(text)?))
    }

    /// The tokens and managers to join with, when this offer can be joined.
    pub(crate) fn joinable(&self, as_manager: bool) -> Option<(Vec<String>, String)> {
        let token = if as_manager {
            self.manager_token.as_ref()
        } else {
            self.worker_token.as_ref()
        }?;
        (self.cluster.is_some() && !self.managers.is_empty() && !token.is_empty())
            .then(|| (self.managers.clone(), token.clone()))
    }
}
