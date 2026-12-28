//! The edge's refusals: settings that need a gateway in reach, or that a
//! gateway holds the box against, each as a 409 with a flag a pane keys on.

use super::refusal::Refusal;
use crate::http::reply::Reply;
use actix_web::http::StatusCode;
use actix_web::HttpResponse;

impl Refusal<'_> {
    /// A setting the edge, or the lack of one, stands in the way of.
    pub(super) fn edge(&self) -> Option<HttpResponse> {
        let error = self.value();
        // Sharing turned on with no edge gateway in reach (`crate::edge`):
        // 409 with the reason and a flag the Mesh pane keys on, so the switch
        // can say why it did not take rather than "command failed".
        if let Some(why) = error.downcast_ref::<crate::edge::EdgeRequired>() {
            tracing::warn!(
                setting = why.setting(),
                "refused: no edge gateway reachable"
            );
            return Some(
                HttpResponse::build(StatusCode::CONFLICT).json(serde_json::json!({
                    "error": why.to_string(),
                    "edgeRequired": true,
                    "setting": why.setting(),
                })),
            );
        }
        // A feature that works only through an edge (`crate::edge::EdgeOnly`).
        if let Some(why) = error.downcast_ref::<crate::edge::EdgeOnlyRefused>() {
            tracing::warn!(
                setting = why.setting(),
                "refused: no edge gateway reachable"
            );
            return Some(
                HttpResponse::build(StatusCode::CONFLICT).json(serde_json::json!({
                    "error": why.to_string(),
                    "edgeRequired": true,
                    "setting": why.setting(),
                })),
            );
        }
        // A setting only an edge serves, on a box built edgeless.
        if let Some(why) = error.downcast_ref::<crate::edge::EdgelessRefusal>() {
            tracing::warn!(setting = why.setting(), "refused: this box is edgeless");
            return Some(
                HttpResponse::build(StatusCode::CONFLICT).json(serde_json::json!({
                    "error": why.to_string(),
                    "edgeless": true,
                    "setting": why.setting(),
                })),
            );
        }
        // Sharing with this network turned on with no local edge gateway in reach.
        if let Some(why) = error.downcast_ref::<crate::edge::LocalGatewayRequired>() {
            tracing::warn!("refused: no local edge gateway reachable");
            return Some(
                HttpResponse::build(StatusCode::CONFLICT).json(serde_json::json!({
                    "error": why.to_string(),
                    "localGatewayRequired": true,
                    "setting": "losos.sharingLocally",
                })),
            );
        }
        // The mesh join on a box the edge cannot enrol (`crate::edge::
        // MeshName::check`): the sentence, as a 409 with its own flag, rather than a
        // rebuild that fails on the same rule.
        if let Some(why) = error.downcast_ref::<crate::edge::MeshNotReady>() {
            tracing::warn!(reason = %why, "refused: the mesh join cannot enrol");
            return Some(
                HttpResponse::build(StatusCode::CONFLICT).json(serde_json::json!({
                    "error": why.to_string(),
                    "meshNotReady": true,
                })),
            );
        }
        // Trading asked of a box whose edges are all a company's own: the
        // sentence, as a 409, with a flag the Market pane can key on.
        if let Some(why) = error.downcast_ref::<crate::edge::OfficialEdgeRequired>() {
            tracing::warn!("refused: no official edge reachable, trading is off");
            return Some(
                HttpResponse::build(StatusCode::CONFLICT).json(serde_json::json!({
                    "error": why.to_string(),
                    "officialEdgeRequired": true,
                })),
            );
        }
        // A move to a secondary cluster with no gateway in reach, or one a
        // custom domain holds the box against.
        if let Some(why) = error.downcast_ref::<crate::edge::ClusterNotInReach>() {
            return Some(Reply::err(StatusCode::CONFLICT, &why.to_string()));
        }
        if let Some(why) = error.downcast_ref::<crate::edge::PathNotInReach>() {
            return Some(Reply::err(StatusCode::CONFLICT, &why.to_string()));
        }
        if let Some(why) = error.downcast_ref::<crate::edge::PathNotUsable>() {
            return Some(Reply::err(StatusCode::CONFLICT, &why.to_string()));
        }
        if let Some(why) = error.downcast_ref::<crate::edge::HeldByDomain>() {
            return Some(
                HttpResponse::build(StatusCode::CONFLICT).json(serde_json::json!({
                    "error": why.to_string(),
                    "heldByDomain": true,
                })),
            );
        }
        // Management switched on with no company edge in use (`crate::edge::
        // Manager::candidate`): the sentence, as a 409.
        if let Some(why) = error.downcast_ref::<crate::edge::NotManageable>() {
            return Some(
                HttpResponse::build(StatusCode::CONFLICT).json(serde_json::json!({
                    "error": why.to_string(),
                    "notManageable": true,
                })),
            );
        }
        None
    }
}
