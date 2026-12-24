//! What `GET /api/edge` answers on a box, for each thing a scan can find.

use serde_json::{json, Value};

/// An official edge in reach.
pub(super) fn official() -> Value {
    json!({
      "reachable": true,
      "official": true,
      "edges": [
        {
          "name": "register.losos.dasmat.us",
          "official": true,
          "url": "https://register.losos.dasmat.us",
          "source": "configured"
        }
      ],
      "lanSearched": true,
      "configuredUrl": "https://register.losos.dasmat.us",
      "checkedAt": 1_791_960_000,
      "discovery": { "state": "found", "lastLookedAt": 1_791_960_000 },
      "edgeless": false
    })
}

/// GET /api/edge on a box built with `losos.edgeless`.
pub(super) fn edgeless() -> Value {
    json!({
      "reachable": false,
      "official": false,
      "edges": [],
      "lanSearched": false,
      "configuredUrl": null,
      "checkedAt": 1_791_960_000,
      "discovery": { "state": "none", "lastLookedAt": null },
      "edgeless": true
    })
}

/// A browse in flight, nothing answered, no host named.
pub(super) fn searching() -> Value {
    json!({
      "reachable": false,
      "official": false,
      "edges": [],
      "lanSearched": false,
      "configuredUrl": null,
      "checkedAt": null,
      "discovery": { "state": "searching", "lastLookedAt": null },
      "edgeless": false
    })
}

/// A LAN edge gateway that answered. No baked-in public host.
pub(super) fn found_lan() -> Value {
    json!({
      "reachable": true,
      "official": false,
      "edges": [
        {
          "name": "office-edge",
          "member": "office-edge",
          "official": false,
          "url": "http://edge.local:8443",
          "source": "lan",
          "tier": "secondary",
          "latencyMs": 12,
          "version": "0.6.0",
          "tunnel": "edge.local:2333"
        },
        {
          "name": "garage",
          "member": "garage",
          "official": false,
          "url": "http://garage.local:8443",
          "source": "lan",
          "tier": "secondary",
          "latencyMs": 48,
          "tunnel": "garage.local:2333"
        }
      ],
      "path": {
        "name": "office-edge",
        "url": "http://edge.local:8443",
        "source": "lan",
        "tunnel": "edge.local:2333",
        "tier": "secondary",
        "member": "office-edge"
      },
      "preferredUrl": "http://edge.local:8443",
      "lanSearched": true,
      "configuredUrl": null,
      "checkedAt": 1_791_960_000,
      "discovery": { "state": "found", "lastLookedAt": 1_791_960_000 },
      "edgeless": false
    })
}
