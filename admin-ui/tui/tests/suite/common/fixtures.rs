//! What a box and an edge answer, for the pane tests and the screenshots.
//! The shapes are the web UI's (admin-ui/app/src/lib/api.ts) and the edge's
//! (edge/registrar/src/server/operator.rs).

use std::sync::Mutex;

use losos::envelope::{Answer, Transport};
use losos::problem::Result;
use serde_json::{json, Value};

#[path = "options.rs"]
mod options;

const GIB: f64 = 1024.0 * 1024.0 * 1024.0;

pub(crate) fn settings() -> Value {
    json!({
      "sharingMyStorage": false,
      "hostName": "mattbox",
      "gpuEnable": false,
      "proxyEnable": false,
      "clusterEnable": true,
      "shareCompute": true,
      "computeWindowStart": "23:00",
      "computeWindowEnd": "07:00",
      "hardeningApparmor": false,
      "hardeningMalloc": true,
      "hardeningNosmt": false,
      "hardeningUsbguard": false
    })
}

pub(crate) fn state() -> Value {
    json!({
      "mode": "local",
      "sharing": false
    })
}

pub(crate) fn status() -> Value {
    json!({
      "state": "idle",
      "progress": 0,
      "message": ""
    })
}

pub(crate) fn storage() -> Value {
    json!({
      "totalBytes": 500_363_689_984_u64,
      "usedBytes": 140_660_178_944_u64,
      "reserveBytes": 51_539_607_552_u64
    })
}

pub(crate) fn options() -> Value {
    let options: Vec<Value> = [options::first(), options::second(), options_third()]
        .into_iter()
        .flat_map(|part| part.as_array().cloned().unwrap_or_default())
        .collect();
    json!({
      "available": true,
      "version": 1,
      "options": options,
      "stray": [],
      "excluded": {}
    })
}

/// The last of the options.
fn options_third() -> Value {
    json!([
      {
        "name": "ai.issues.enable",
        "group": "ai",
        "editor": { "kind": "bool" },
        "nixType": "boolean",
        "description": "Issue breakdown. Experimental.",
        "default": false,
        "defaultText": "false",
        "current": false,
        "danger": false,
        "fixed": null,
        "readOnly": false,
        "set": null
      },
      {
        "name": "calls.agent.enable",
        "group": "calls",
        "editor": { "kind": "bool" },
        "nixType": "boolean",
        "description": "Voice agent in calls. Experimental.",
        "default": false,
        "defaultText": "false",
        "current": false,
        "danger": false,
        "fixed": null,
        "readOnly": false,
        "set": null
      },
      {
        "name": "cloud.photos.faces",
        "group": "cloud",
        "editor": { "kind": "bool" },
        "nixType": "boolean",
        "description": "Face grouping in photos. Experimental.",
        "default": false,
        "defaultText": "false",
        "current": false,
        "danger": false,
        "fixed": null,
        "readOnly": false,
        "set": null
      },
      {
        "name": "updates.extraSubstituters",
        "group": "updates",
        "editor": {
          "kind": "list"
        },
        "nixType": "list of string",
        "description": "More binary caches to fetch updates from.",
        "default": [],
        "defaultText": "[ ]",
        "current": [
          "https://cache.losos.dasmat.us"
        ],
        "danger": false,
        "fixed": null,
        "readOnly": false,
        "set": "[ \"https://cache.losos.dasmat.us\" ]"
      }
    ])
}

pub(crate) fn apps() -> Value {
    json!({
      "available": true,
      "apps": [
        {
          "release": "jellyfin",
          "kind": "compose",
          "title": "Jellyfin",
          "runAs": "notshared",
          "frontPort": 31080,
          "appPort": 8096,
          "phase": "running",
          "message": null,
          "updatedAt": 1_791_960_000
        },
        {
          "release": "vaultwarden",
          "kind": "compose",
          "title": "Vaultwarden",
          "runAs": "notshared",
          "frontPort": 31081,
          "appPort": null,
          "phase": "installing",
          "message": null,
          "updatedAt": 1_791_960_100
        }
      ]
    })
}

pub(crate) fn edge() -> Value {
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
      "discovery": { "state": "found", "lastLookedAt": 1_791_960_000 }
    })
}

/// GET /api/edge on a box built with `losos.edgeless`.
pub(crate) fn edge_edgeless() -> Value {
    json!({
      "reachable": false,
      "official": false,
      "edges": [],
      "lanSearched": false,
      "configuredUrl": null,
      "checkedAt": 1_791_960_000,
      "edgeless": true
    })
}

/// A browse in flight, nothing answered, no host named.
pub(crate) fn edge_searching() -> Value {
    json!({
      "reachable": false,
      "official": false,
      "edges": [],
      "lanSearched": false,
      "configuredUrl": null,
      "checkedAt": null,
      "discovery": { "state": "searching", "lastLookedAt": null }
    })
}

/// A LAN edge gateway that answered. No baked-in public host.
pub(crate) fn edge_found_lan() -> Value {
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
      "discovery": { "state": "found", "lastLookedAt": 1_791_960_000 }
    })
}

pub(crate) fn box_route_searching(method: &str, path: &str, body: &Value) -> (u16, Value) {
    let p = path.split('?').next().unwrap_or(path);
    if method == "GET" && p == "/api/edge" {
        return (200, edge_searching());
    }
    box_route(method, path, body)
}

pub(crate) fn box_route_found_lan(method: &str, path: &str, body: &Value) -> (u16, Value) {
    let p = path.split('?').next().unwrap_or(path);
    if method == "GET" && p == "/api/edge" {
        return (200, edge_found_lan());
    }
    box_route(method, path, body)
}

pub(crate) fn config() -> Value {
    json!({
      "enabled": true,
      "repository": {
        "owner": "matus",
        "name": "losos-config",
        "url": "/repos/matus/losos-config",
        "clone": "http://127.0.0.1:3000/matus/losos-config.git",
        "viaServer": true
      },
      "head": {
        "sha": "4f2a9c1e0b7d",
        "branch": "main"
      },
      "log": [
        {
          "sha": "4f2a9c1e0b7d",
          "when": "2026-10-13T21:04:00Z",
          "subject": "Lend compute 23:00 to 07:00"
        },
        {
          "sha": "b81d3e5f2c90",
          "when": "2026-10-12T18:30:00Z",
          "subject": "Turn on hardened malloc"
        },
        {
          "sha": "09ac77d1e4b2",
          "when": "2026-10-10T09:12:00Z",
          "subject": "Install the box"
        }
      ],
      "sync": {
        "state": "ok",
        "detail": "Up to date with LosOS Repos.",
        "syncedAt": "2026-10-14T08:00:00Z",
        "remoteHead": "4f2a9c1e0b7d"
      },
      "upstream": {
        "url": "https://github.com/dasmatus/losos",
        "branch": "main",
        "report": {
          "state": "ok",
          "detail": "Following the published tree.",
          "syncedAt": "2026-10-14T03:00:00Z",
          "remoteHead": "c0ffee123456"
        }
      }
    })
}

pub(crate) fn backup() -> Value {
    json!({
      "target": {
        "endpoint": "https://s3.eu-central-1.amazonaws.com",
        "bucket": "matus-losos",
        "prefix": "mattbox",
        "region": "eu-central-1",
        "accessKeyId": "AKIAEXAMPLE7Q",
        "hasSecret": true,
        "storageClass": "standard"
      },
      "last": {
        "time": 1_791_932_400,
        "snapshot": "a1b2c3d4",
        "files": 48213,
        "bytes": 98_784_247_808_u64
      },
      "job": null,
      "erase": null,
      "lastErase": null,
      "graceSeconds": 600
    })
}

pub(crate) fn edge_overview() -> Value {
    json!({
      "health": true,
      "version": "0.1.0",
      "identity": {
        "official": true,
        "name": "losos edge eu-1",
        "url": "https://register.losos.dasmat.us",
        "notAfter": 1_806_451_200
      },
      "tenants": [
        {
          "id": "mattbox",
          "hostname": "mattbox",
          "seenAgoSecs": 21,
          "via": null
        },
        {
          "id": "zuzkabox",
          "hostname": "zuzka-nas",
          "seenAgoSecs": 48,
          "via": null
        },
        {
          "id": "office-01",
          "hostname": "office-01",
          "seenAgoSecs": 3900,
          "via": null
        }
      ],
      "enrolled": 1,
      "routes": 2,
      "domains": 1,
      "optIns": {
        "mesh": true,
        "market": true,
        "domains": true,
        "enrolment": false,
        "uplink": false
      }
    })
}

pub(crate) fn edge_secrets() -> Value {
    json!([
      {
        "name": "usdc-rpc-base",
        "sealed": true,
        "updated": 1_791_835_980
      },
      {
        "name": "ens-rpc",
        "sealed": true,
        "updated": 1_791_836_040
      },
      {
        "name": "usdc-releaser-key",
        "sealed": false,
        "updated": null
      }
    ])
}

pub(crate) fn edge_releaser() -> Value {
    json!({
      "address": "0x1111111111111111111111111111111111111111",
      "networks": [
        {
          "network": "base-sepolia",
          "escrow": "0xe5c0000000000000000000000000000000000001",
          "balanceWei": "12500000000000000",
          "escrowAgrees": true,
          "error": null
        },
        {
          "network": "arbitrum-sepolia",
          "escrow": "0xe5c0000000000000000000000000000000000002",
          "balanceWei": "0",
          "escrowAgrees": false,
          "error": null
        },
        {
          "network": "optimism-sepolia",
          "escrow": "0xe5c0000000000000000000000000000000000003",
          "balanceWei": null,
          "escrowAgrees": null,
          "error": "the network's endpoint is not sealed yet"
        }
      ]
    })
}

/// The box's routes.
pub(crate) fn box_route(method: &str, path: &str, body: &Value) -> (u16, Value) {
    let p = path.split('?').next().unwrap_or(path);
    match (method, p) {
        ("GET", "/api/health") => (200, json!({ "ok": true })),
        ("GET", "/api/state") => (200, state()),
        ("GET", "/api/settings") => (200, settings()),
        ("GET", "/api/status") => (200, status()),
        ("GET", "/api/storage") => (200, storage()),
        ("GET", "/api/options") => (200, options()),
        ("GET", "/api/apps") => (200, apps()),
        ("GET", "/api/edge") => (200, edge()),
        _ => box_route_rest(method, path, body),
    }
}

/// The box's routes, with GET /api/edge as an edgeless box answers it.
/// Cluster join and the tunnel stay off: modules/edgeless.nix holds them.
pub(crate) fn box_route_edgeless(method: &str, path: &str, body: &Value) -> (u16, Value) {
    let p = path.split('?').next().unwrap_or(path);
    if method == "GET" && p == "/api/edge" {
        return (200, edge_edgeless());
    }
    if method == "GET" && p == "/api/settings" {
        let mut s = settings();
        s["clusterEnable"] = json!(false);
        s["shareCompute"] = json!(false);
        s["proxyEnable"] = json!(false);
        return (200, s);
    }
    box_route(method, path, body)
}

fn box_route_rest(method: &str, path: &str, body: &Value) -> (u16, Value) {
    let p = path.split('?').next().unwrap_or(path);
    match (method, p) {
        ("GET", "/api/backup") => (200, backup()),
        ("POST", "/api/apply") => match body.as_str() {
            Some(text) if text.contains("losos.hostName") => (200, json!({ "job": "job-1" })),
            _ => (400, json!({ "error": "not overrides.nix" })),
        },
        ("GET", "/api/storage/disks") => (
            200,
            json!({ "disks": [
                { "path": "/dev/vdb", "name": "vdb", "sizeBytes": 500_107_862_016_u64, "model": "Samsung SSD 870", "serial": "S1", "blank": true, "reason": null },
                { "path": "/dev/vdc", "name": "vdc", "sizeBytes": 250_059_350_016_u64, "model": "WD Blue", "serial": "S2", "blank": false, "reason": "It has a filesystem on it (ext4), so it is not blank." },
            ] }),
        ),
        ("POST", "/api/storage/disks") => (
            200,
            json!({ "added": body["path"], "grow": { "grew": true, "beforeBytes": 466.0 * GIB, "afterBytes": 932.0 * GIB, "claimedBytes": 466.0 * GIB } }),
        ),
        ("POST", "/api/grow") => (
            200,
            json!({ "grew": true, "beforeBytes": 466.0 * GIB, "afterBytes": 514.0 * GIB, "claimedBytes": 48.0 * GIB }),
        ),
        ("POST", "/api/apps/remove") => {
            let mut app = apps()["apps"][0].clone();
            app["phase"] = json!("removing");
            (200, app)
        }
        ("POST", "/api/backup/run") => (200, json!({ "job": "backup-1" })),
        ("GET", "/api/config") | ("POST", "/api/config/sync") => (200, config()),
        ("POST", "/api/config/update") => {
            let mut doc = config();
            doc["job"] = json!("job-7");
            (200, doc)
        }
        ("POST", "/api/devices/cloud") => (
            200,
            json!({ "user": "notshared", "appPassword": "AbCd-EfGh-1234", "path": "/remote.php/dav/files/notshared/" }),
        ),
        ("POST", "/api/devices/repos") => (
            200,
            json!({ "user": "notshared", "token": "9f8e7d6c5b4a", "path": "/repos/" }),
        ),
        ("GET" | "POST", _) => (404, json!({ "error": format!("no route {p}") })),
        _ => (405, json!({ "error": "method" })),
    }
}

/// The edge's routes.
pub(crate) fn edge_route(method: &str, path: &str, body: &Value) -> (u16, Value) {
    match (method, path) {
        ("GET", "/overview") => (200, edge_overview()),
        ("GET", "/secrets") => (200, edge_secrets()),
        ("POST", "/secrets") => {
            let (Some(name), Some(_)) = (body["name"].as_str(), body["value"].as_str()) else {
                return (400, json!({ "error": "name and value" }));
            };
            if !edge_secrets()
                .as_array()
                .unwrap()
                .iter()
                .any(|s| s["name"] == name)
            {
                return (404, json!({ "error": format!("no secret {name}") }));
            }
            (200, json!({ "sealed": true, "name": name }))
        }
        ("POST", "/reconcile") => (200, json!({ "reconciled": true })),
        ("GET", "/escrow/releaser") => (200, edge_releaser()),
        ("POST", "/escrow/releaser") => {
            if body["replace"] != json!(true) {
                return (
                    409,
                    json!({ "error": "this edge already has a releaser key; pass replace to make a new one" }),
                );
            }
            (
                200,
                json!({ "address": "0x2222222222222222222222222222222222222222", "replaced": true, "report": "usdc-releaser-key: sealed" }),
            )
        }
        _ => (404, json!({ "error": format!("no route {path}") })),
    }
}

/// A transport that answers from a route table and records every call.
pub(crate) struct Fixture {
    route: fn(&str, &str, &Value) -> (u16, Value),
    pub calls: Mutex<Vec<(String, String, Value)>>,
}

impl Fixture {
    pub(crate) fn new(route: fn(&str, &str, &Value) -> (u16, Value)) -> Fixture {
        Fixture {
            route,
            calls: Mutex::new(Vec::new()),
        }
    }
}

impl Transport for Fixture {
    fn request(&self, method: &str, path: &str, body: Value) -> Result<Answer> {
        self.calls
            .lock()
            .unwrap()
            .push((method.to_string(), path.to_string(), body.clone()));
        let (status, body) = (self.route)(method, path, &body);
        Ok(Answer {
            status,
            body,
            sealed: true,
        })
    }
}
