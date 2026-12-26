//! The parts of [`crate::choose_path`] that read one rule against the edges.

use super::{weight, Bans, Edge, EdgePath, PathRule, Source, Tier};
use alloc::vec::Vec;

impl<'a> PathRule<'a> {
    /// The registrar URL the box uses now, when it or its official cluster
    /// is banned.
    pub(crate) fn banned_current(&self, edges: &[Edge], bans: &Bans) -> Option<&'a str> {
        self.current.filter(|cur| {
            let mut matching = edges.iter().filter(|e| e.url == *cur);
            match matching.next() {
                None => bans.banned(cur, None),
                Some(first) => {
                    bans.banned(&first.url, first.official_cluster.as_deref())
                        || matching.any(|e| bans.banned(&e.url, e.official_cluster.as_deref()))
                }
            }
        })
    }

    /// Whether the box leaves the edge `held` names, which is banned or one
    /// it disabled for tampering. An edge that is only out of reach is kept.
    pub(crate) fn leaves_hold(held: &EdgePath, edges: &[Edge], bans: &Bans) -> bool {
        let same = |edge: &Edge| edge.url.trim_end_matches('/') == held.url.trim_end_matches('/');
        bans.banned(&held.url, held.official_cluster.as_deref())
            || edges.iter().any(|edge| edge.disabled() && same(edge))
    }

    /// The edge among `candidates` the box is on now, so it stays there.
    pub(crate) fn stay(candidates: &[&Edge], current: Option<&str>) -> Option<EdgePath> {
        candidates
            .iter()
            .find(|e| Some(e.url.as_str()) == current)
            .map(|e| EdgePath::of(e))
    }

    /// The tertiary edge: an official one spread by the seed, else a
    /// configured one, else any; the current one first in each case.
    pub(crate) fn tertiary(&self, open: &[&Edge], current: Option<&str>) -> Option<EdgePath> {
        let tertiary: Vec<&Edge> = open
            .iter()
            .copied()
            .filter(|e| e.tier == Tier::Tertiary)
            .collect();
        let officials: Vec<&Edge> = tertiary.iter().copied().filter(|e| e.official).collect();
        if officials.is_empty() {
            let configured: Vec<&Edge> = tertiary
                .iter()
                .copied()
                .filter(|e| e.source == Source::Configured)
                .collect();
            let pool = if configured.is_empty() {
                &tertiary
            } else {
                &configured
            };
            Self::stay(pool, current).or_else(|| pool.first().map(|e| EdgePath::of(e)))
        } else {
            Self::stay(&officials, current).or_else(|| {
                officials
                    .iter()
                    .max_by_key(|e| weight(self.seed, &e.url))
                    .map(|e| EdgePath::of(e))
            })
        }
    }
}
