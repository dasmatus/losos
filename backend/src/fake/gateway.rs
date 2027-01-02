//! The fake's link to an edge: the real path rule over the scripted scan, and
//! what the edge answered.

use super::FakeLosos;
use crate::edge::{EdgeAnswer, EdgeStatus, PathRule, Reach, Tier};

impl FakeLosos {
    /// Connect to the gateway at `url`, or leave the one in use.
    pub(super) fn connect_edge(&mut self, url: Option<&str>) -> anyhow::Result<EdgeStatus> {
        let mut member_of = self.edge.cluster().clone();
        self.preferred_url = None;
        if let Some(url) = url {
            let edge = Reach::connect(&self.edge, url)?;
            if edge.tier() == Tier::Secondary {
                member_of = Some(crate::edge::cluster_key(edge));
            }
            self.preferred_url = Some(edge.url().clone());
        }
        self.edge.route(
            &PathRule::default()
                .with_member_of(member_of.as_deref())
                .with_current(url)
                .with_seed("box"),
        );
        Ok(self.edge.clone())
    }

    /// The answer of the edge in use. Every edge takes the box unless a test
    /// says otherwise ([`FakeLosos::set_edge_said`]).
    pub(super) fn gateway_answer(&self) -> Option<EdgeAnswer> {
        let url = self.edge.path().as_ref()?.url();
        EdgeAnswer::parse(&format!(r#"{{"url":"{url}",{}}}"#, self.edge_said))
    }
}
