//! The configuration a mock box answers with.

use serde_json::{json, Value};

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
