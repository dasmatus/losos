//! Whether the owner may move the box to an edge or a cluster, by the last
//! scan.

use alloc::string::{String, ToString};
use losos_edge_path::{Edge, EdgeStatus};

/// Refused: the owner asked to move the box to a secondary cluster none of
/// whose gateways is in reach.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, losos_fields::Fields)]
#[fields(names(value), new)]
#[error("no gateway of the cluster {0} answers on this network, so the box cannot move there")]
pub struct ClusterNotInReach(String);

/// Refused: a live custom domain holds the box to the edge that serves it.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, losos_fields::Fields)]
#[fields(names(value), new)]
#[error("this box has a custom domain served through {0}, so it stays on that edge; remove the domain first to move the box")]
pub struct HeldByDomain(String);

/// Refused: the owner asked to connect to an edge gateway that did not
/// answer the last scan.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, losos_fields::Fields)]
#[fields(names(value), new)]
#[error("no edge gateway at {0} answers on this network, so this box cannot connect to it")]
pub struct PathNotInReach(String);

/// Refused: the gateway answered, but this box cannot use it (no tunnel,
/// or it proved tampered).
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error(
    "the edge gateway at {0} cannot be used: it has no tunnel, or this box has stopped using it"
)]
pub struct PathNotUsable(String);

/// The checks on a move the owner asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Reach;

impl Reach {
    /// Check a connect to `url`: the gateway must have answered, must be
    /// usable as a path, and no custom domain may hold the box elsewhere.
    ///
    /// # Errors
    /// [`HeldByDomain`], [`PathNotInReach`], or [`PathNotUsable`].
    pub fn connect<'a>(status: &'a EdgeStatus, url: &str) -> anyhow::Result<&'a Edge> {
        let url = url.trim().trim_end_matches('/');
        if let Some(held) = status.held() {
            if held.trim_end_matches('/') != url {
                return Err(HeldByDomain(held.clone()).into());
            }
        }
        let edge = status
            .edges()
            .iter()
            .find(|edge| edge.url().trim_end_matches('/') == url)
            .ok_or_else(|| PathNotInReach(url.to_string()))?;
        if edge.disabled() || edge.tunnel().as_deref().is_none_or(str::is_empty) {
            return Err(PathNotUsable(url.to_string()).into());
        }
        Ok(edge)
    }

    /// Check a move to `cluster`.
    ///
    /// # Errors
    /// [`HeldByDomain`] while a custom domain holds the box, and
    /// [`ClusterNotInReach`] when no gateway of `cluster` answered.
    pub fn join(status: &EdgeStatus, cluster: &str) -> anyhow::Result<()> {
        if let Some(url) = status.held() {
            return Err(HeldByDomain(url.clone()).into());
        }
        if status
            .clusters()
            .iter()
            .any(|known| *known.name() == cluster)
        {
            Ok(())
        } else {
            Err(ClusterNotInReach(cluster.to_string()).into())
        }
    }
}
