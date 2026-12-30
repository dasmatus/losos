//! The edge's refusals: settings that need a gateway in reach, or that a
//! gateway holds the box against, each as a 409 with a flag a pane keys on.

use alloc::string::ToString;

use losos_edge_core::{
    ClusterNotInReach, EdgeOnlyRefused, EdgeRequired, EdgelessRefusal, HeldByDomain,
    LocalGatewayRequired, MeshNotReady, NotManageable, OfficialEdgeRequired, PathNotInReach,
    PathNotUsable,
};

use super::Refusal;
use crate::answer::Answer;

impl Refusal<'_> {
    /// A setting the edge, or the lack of one, stands in the way of.
    pub(super) fn edge(&self) -> Option<Answer> {
        self.setting()
            .or_else(|| self.gateway())
            .or_else(|| self.moving())
    }

    /// One setting that needs an edge, or that an edgeless box never has.
    fn setting(&self) -> Option<Answer> {
        // Sharing turned on, or a feature that works only through an edge,
        // with no edge in reach.
        let required = self
            .known::<EdgeRequired>()
            .map(|why| (why.to_string(), why.setting()))
            .or_else(|| {
                self.known::<EdgeOnlyRefused>()
                    .map(|why| (why.to_string(), why.setting()))
            });
        if let Some((why, setting)) = required {
            tracing::warn!(setting, "refused: no edge gateway reachable");
            return Some(
                Answer::said(409, why)
                    .with("edgeRequired", true)
                    .with("setting", setting),
            );
        }
        let why = self.known::<EdgelessRefusal>()?;
        tracing::warn!(setting = why.setting(), "refused: this box is edgeless");
        Some(
            Answer::said(409, why.to_string())
                .with("edgeless", true)
                .with("setting", why.setting()),
        )
    }

    /// The wrong kind of edge, or a box it cannot enrol.
    fn gateway(&self) -> Option<Answer> {
        if let Some(why) = self.sentence::<LocalGatewayRequired>() {
            tracing::warn!("refused: no local edge gateway reachable");
            return Some(
                Answer::said(409, why)
                    .with("localGatewayRequired", true)
                    .with("setting", "losos.sharingLocally"),
            );
        }
        if let Some(why) = self.sentence::<MeshNotReady>() {
            tracing::warn!(reason = %why, "refused: the mesh join cannot enrol");
            return Some(Answer::said(409, why).with("meshNotReady", true));
        }
        let why = self.sentence::<OfficialEdgeRequired>()?;
        tracing::warn!("refused: no official edge reachable, trading is off");
        Some(Answer::said(409, why).with("officialEdgeRequired", true))
    }

    /// A move to an edge or a cluster that cannot be made, or an edge that
    /// may not manage the box.
    fn moving(&self) -> Option<Answer> {
        self.sentence::<ClusterNotInReach>()
            .or_else(|| self.sentence::<PathNotInReach>())
            .or_else(|| self.sentence::<PathNotUsable>())
            .map(|why| Answer::said(409, why))
            .or_else(|| {
                self.sentence::<HeldByDomain>()
                    .map(|why| Answer::said(409, why).with("heldByDomain", true))
            })
            .or_else(|| {
                self.sentence::<NotManageable>()
                    .map(|why| Answer::said(409, why).with("notManageable", true))
            })
    }
}
