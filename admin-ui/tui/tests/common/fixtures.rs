//! What a box and an edge answer, for the pane tests and the screenshots.
//! The shapes are the web UI's (admin-ui/app/src/lib/api.ts) and the edge's
//! (edge/registrar/src/server/operator.rs).

#![allow(dead_code)]

use std::sync::Mutex;

use losos::envelope::{Answer, Transport};
use losos::problem::Result;
use serde_json::{json, Value};

const GIB: f64 = 1024.0 * 1024.0 * 1024.0;

pub fn settings() -> Value {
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

pub fn state() -> Value {
    json!({
      "mode": "local",
      "sharing": false
    })
}

pub fn status() -> Value {
    json!({
      "state": "idle",
      "progress": 0,
      "message": ""
    })
}

pub fn storage() -> Value {
    json!({
      "totalBytes": 500363689984_u64,
      "usedBytes": 140660178944_u64,
      "reserveBytes": 51539607552_u64
    })
}

pub fn options() -> Value {
    json!({
      "available": true,
      "version": 1,
      "options": [
        {
          "name": "hostName",
          "group": "general",
          "editor": {
            "kind": "str"
          },
          "nixType": "string",
          "description": "The name this box answers to on the local network.",
          "default": "mattbox",
          "defaultText": "\"mattbox\"",
          "current": "mattbox",
          "danger": true,
          "fixed": null,
          "readOnly": false,
          "set": "\"mattbox\""
        },
        {
          "name": "sharingMyStorage",
          "group": "general",
          "editor": {
            "kind": "bool"
          },
          "nixType": "boolean",
          "description": "Lend spare disk to the mesh.",
          "default": false,
          "defaultText": "false",
          "current": false,
          "danger": false,
          "fixed": null,
          "readOnly": false,
          "set": "false"
        },
        {
          "name": "tpm.enable",
          "group": "tpm",
          "editor": {
            "kind": "bool"
          },
          "nixType": "boolean",
          "description": "Unlock the encrypted disk with the TPM.",
          "default": true,
          "defaultText": "true",
          "current": true,
          "danger": true,
          "fixed": "installer",
          "readOnly": true,
          "set": null
        },
        {
          "name": "cloud.trashDays",
          "group": "cloud",
          "editor": {
            "kind": "int",
            "min": 1,
            "max": 365
          },
          "nixType": "integer between 1 and 365 (both inclusive)",
          "description": "How many days a deleted file stays in LosOS Cloud's trash before it is deleted for good.",
          "default": 30,
          "defaultText": "30",
          "current": 14,
          "danger": false,
          "fixed": null,
          "readOnly": false,
          "set": "14"
        },
        {
          "name": "ai.disable",
          "group": "ai",
          "editor": { "kind": "bool" },
          "nixType": "boolean",
          "description": "Turn off every AI feature on this box.",
          "default": true,
          "defaultText": "true",
          "current": true,
          "danger": false,
          "fixed": null,
          "readOnly": false,
          "set": null
        },
        {
          "name": "ai.office.enable",
          "group": "ai",
          "editor": { "kind": "bool" },
          "nixType": "boolean",
          "description": "Ask AI in LosOS Office.",
          "default": true,
          "defaultText": "true",
          "current": true,
          "danger": false,
          "fixed": null,
          "readOnly": false,
          "set": null
        },
        {
          "name": "assistant.enable",
          "group": "assistant",
          "editor": { "kind": "bool" },
          "nixType": "boolean",
          "description": "Ask AI in the other apps. Experimental.",
          "default": false,
          "defaultText": "false",
          "current": false,
          "danger": false,
          "fixed": null,
          "readOnly": false,
          "set": null
        },
        {
          "name": "builder.enable",
          "group": "builder",
          "editor": { "kind": "bool" },
          "nixType": "boolean",
          "description": "Build with AI. Experimental.",
          "default": false,
          "defaultText": "false",
          "current": false,
          "danger": false,
          "fixed": null,
          "readOnly": false,
          "set": null
        },
        {
          "name": "tag.enable",
          "group": "tag",
          "editor": { "kind": "bool" },
          "nixType": "boolean",
          "description": "LosOS Tag. Experimental.",
          "default": false,
          "defaultText": "false",
          "current": false,
          "danger": false,
          "fixed": null,
          "readOnly": false,
          "set": null
        },
        {
          "name": "ai.review.enable",
          "group": "ai",
          "editor": { "kind": "bool" },
          "nixType": "boolean",
          "description": "LosOS Reviewer. Experimental.",
          "default": false,
          "defaultText": "false",
          "current": false,
          "danger": false,
          "fixed": null,
          "readOnly": false,
          "set": null
        },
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
      ],
      "stray": [],
      "excluded": {}
    })
}

pub fn apps() -> Value {
    json!({
      "available": true,
      "sharedAvailable": true,
      "apps": [
        {
          "release": "jellyfin",
          "chart": {
            "repo": "https://jellyfin.github.io/jellyfin-helm",
            "name": "jellyfin",
            "version": "2.3.0"
          },
          "runAs": "notshared",
          "values": {},
          "valuesYaml": null,
          "frontPort": 31080,
          "appPort": 8096,
          "phase": "running",
          "message": null,
          "updatedAt": 1791960000
        },
        {
          "release": "vaultwarden",
          "chart": {
            "repo": "https://guerzon.github.io/vaultwarden",
            "name": "vaultwarden",
            "version": "0.31.8"
          },
          "runAs": "notshared",
          "values": {},
          "valuesYaml": null,
          "frontPort": 31081,
          "appPort": null,
          "phase": "installing",
          "message": null,
          "updatedAt": 1791960100
        }
      ]
    })
}

pub fn search() -> Value {
    json!({
      "sources": [
        "Artifact Hub"
      ],
      "results": [
        {
          "id": "immich",
          "name": "immich",
          "source": "Artifact Hub",
          "summary": "Self-hosted photo and video backup.",
          "version": "0.9.3",
          "chart": {
            "repo": "https://immich-app.github.io/immich-charts",
            "name": "immich",
            "version": "0.9.3"
          }
        },
        {
          "id": "jellyfin",
          "name": "jellyfin",
          "source": "Artifact Hub",
          "summary": "The free software media system.",
          "version": "2.3.0",
          "chart": {
            "repo": "https://jellyfin.github.io/jellyfin-helm",
            "name": "jellyfin",
            "version": "2.3.0"
          }
        }
      ]
    })
}

pub fn edge() -> Value {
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
      "checkedAt": 1791960000,
      "discovery": { "state": "found", "lastLookedAt": 1791960000 }
    })
}

/// GET /api/edge when the search found nothing (not edgeless).
pub fn edge_none() -> Value {
    json!({
      "reachable": false,
      "official": false,
      "edges": [],
      "lanSearched": true,
      "configuredUrl": null,
      "checkedAt": 1791960000
    })
}

/// GET /api/edge on a box built with `losos.edgeless`.
pub fn edge_edgeless() -> Value {
    json!({
      "reachable": false,
      "official": false,
      "edges": [],
      "lanSearched": false,
      "configuredUrl": null,
      "checkedAt": 1791960000,
      "edgeless": true
    })
}

/// A browse in flight, nothing answered, no host named.
pub fn edge_searching() -> Value {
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
pub fn edge_found_lan() -> Value {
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
      "checkedAt": 1791960000,
      "discovery": { "state": "found", "lastLookedAt": 1791960000 }
    })
}

pub fn box_route_searching(method: &str, path: &str, body: &Value) -> (u16, Value) {
    let p = path.split('?').next().unwrap_or(path);
    if method == "GET" && p == "/api/edge" {
        return (200, edge_searching());
    }
    box_route(method, path, body)
}

pub fn box_route_found_lan(method: &str, path: &str, body: &Value) -> (u16, Value) {
    let p = path.split('?').next().unwrap_or(path);
    if method == "GET" && p == "/api/edge" {
        return (200, edge_found_lan());
    }
    box_route(method, path, body)
}

pub fn config() -> Value {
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

pub fn backup() -> Value {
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
        "time": 1791932400,
        "snapshot": "a1b2c3d4",
        "files": 48213,
        "bytes": 98784247808_u64
      },
      "job": null,
      "erase": null,
      "lastErase": null,
      "graceSeconds": 600
    })
}

pub fn edge_overview() -> Value {
    json!({
      "health": true,
      "version": "0.1.0",
      "identity": {
        "official": true,
        "name": "losos edge eu-1",
        "url": "https://register.losos.dasmat.us",
        "notAfter": 1806451200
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

pub fn edge_secrets() -> Value {
    json!([
      {
        "name": "stripe-secret-key",
        "sealed": true,
        "updated": 1791835980
      },
      {
        "name": "stripe-webhook-secret",
        "sealed": true,
        "updated": 1791836040
      },
      {
        "name": "usdc-releaser-key",
        "sealed": false,
        "updated": null
      }
    ])
}

pub fn edge_releaser() -> Value {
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
pub fn box_route(method: &str, path: &str, body: &Value) -> (u16, Value) {
    let p = path.split('?').next().unwrap_or(path);
    match (method, p) {
        ("GET", "/api/health") => (200, json!({ "ok": true })),
        ("GET", "/api/state") => (200, state()),
        ("GET", "/api/settings") => (200, settings()),
        ("GET", "/api/status") => (200, status()),
        ("GET", "/api/storage") => (200, storage()),
        ("GET", "/api/options") => (200, options()),
        ("GET", "/api/apps") => (200, apps()),
        ("GET", "/api/apps/search") => (200, search()),
        ("GET", "/api/apps/chart") => (
            200,
            json!({ "chart": search()["results"][0]["chart"], "release": "immich", "valuesYaml": "", "values": {}, "schema": null }),
        ),
        ("GET", "/api/edge") => (200, edge()),
        _ => box_route_rest(method, path, body),
    }
}

/// The box's routes, with GET /api/edge as a search that found nothing.
pub fn box_route_no_edge(method: &str, path: &str, body: &Value) -> (u16, Value) {
    let p = path.split('?').next().unwrap_or(path);
    if method == "GET" && p == "/api/edge" {
        return (200, edge_none());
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

/// The box's routes, with GET /api/edge as an edgeless box answers it.
/// Cluster join and the tunnel stay off: modules/edgeless.nix holds them.
pub fn box_route_edgeless(method: &str, path: &str, body: &Value) -> (u16, Value) {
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
        ("GET", "/api/config") => (200, config()),
        ("GET", "/api/backup") => (200, backup()),
        ("POST", "/api/apply") => match body.as_str() {
            Some(text) if text.contains("losos.hostName") => (200, json!({ "job": "job-1" })),
            _ => (400, json!({ "error": "not overrides.nix" })),
        },
        ("GET", "/api/storage/disks") => (
            200,
            json!({ "disks": [
                { "path": "/dev/vdb", "name": "vdb", "sizeBytes": 500107862016_u64, "model": "Samsung SSD 870", "serial": "S1", "blank": true, "reason": null },
                { "path": "/dev/vdc", "name": "vdc", "sizeBytes": 250059350016_u64, "model": "WD Blue", "serial": "S2", "blank": false, "reason": "It has a filesystem on it (ext4), so it is not blank." },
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
        ("POST", "/api/apps/install") => {
            let mut app = apps()["apps"][0].clone();
            app["release"] = body["release"].clone();
            app["phase"] = json!("installing");
            (200, app)
        }
        ("POST", "/api/apps/remove") => {
            let mut app = apps()["apps"][0].clone();
            app["phase"] = json!("removing");
            (200, app)
        }
        ("POST", "/api/backup/run") => (200, json!({ "job": "backup-1" })),
        ("POST", "/api/config/sync") => (200, config()),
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
pub fn edge_route(method: &str, path: &str, body: &Value) -> (u16, Value) {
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
pub struct Fixture {
    route: fn(&str, &str, &Value) -> (u16, Value),
    pub calls: Mutex<Vec<(String, String, Value)>>,
}

impl Fixture {
    pub fn new(route: fn(&str, &str, &Value) -> (u16, Value)) -> Fixture {
        Fixture {
            route,
            calls: Mutex::new(Vec::new()),
        }
    }

    pub fn calls(&self) -> Vec<(String, String, Value)> {
        self.calls.lock().unwrap().clone()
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
