//! The box's routes for the Mesh screenshot where the edge search found
//! nothing (not edgeless); only the screenshots draw this state.

use serde_json::{json, Value};

use crate::fixtures::{box_route, settings};

/// A box whose search for an edge gateway came back empty.
pub(crate) struct NoEdge;

impl NoEdge {
    /// GET /api/edge after a search that found nothing.
    fn edge() -> Value {
        json!({
          "reachable": false,
          "official": false,
          "edges": [],
          "lanSearched": true,
          "configuredUrl": null,
          "checkedAt": 1_791_960_000,
          "discovery": { "state": "none", "lastLookedAt": 1_791_960_000 },
          "edgeless": false
        })
    }

    /// The box's routes, with that empty search and sharing off.
    pub(crate) fn route(method: &str, path: &str, body: &Value) -> (u16, Value) {
        let bare = path.split('?').next().unwrap_or(path);
        if method == "GET" && bare == "/api/edge" {
            return (200, Self::edge());
        }
        if method == "GET" && bare == "/api/settings" {
            let mut answer = settings();
            answer["clusterEnable"] = json!(false);
            answer["shareCompute"] = json!(false);
            answer["proxyEnable"] = json!(false);
            return (200, answer);
        }
        box_route(method, path, body)
    }
}
