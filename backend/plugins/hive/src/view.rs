//! `GET /api/hive`: what the Hive section draws, from the service's
//! `peers` answer and the two files it shares with the edge's heartbeat.

use alloc::{string::String, vec::Vec};
use losos_plugin::{Config, Fs};
use serde_json::{json, Value};

use crate::ask::Service;

/// A paired box as the section lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Peer {
    name: String,
    url: String,
    key: String,
    /// The edge has this box's people served there now.
    moved: bool,
}

/// A box the network's edge gateway listed; it keeps copies of volumes this
/// box seals, and nothing else.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Listed {
    name: String,
    key: String,
}

/// The whole answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct View {
    /// The service answered.
    on: bool,
    /// This box shares its storage, so it may stand in for a paired one.
    standby: bool,
    /// This box's key's fingerprint, as its paired boxes know it.
    key: Option<String>,
    peers: Vec<Peer>,
    pool: Vec<Listed>,
}

impl View {
    /// Ask the service and read the files named in the manifest's config.
    #[must_use]
    pub fn read() -> Self {
        let file = |key: &str| Fs::read_optional(&Config::get_or(key, "")).ok().flatten();
        let candidates = file("candidatesFile").map(|b| String::from_utf8_lossy(&b).into_owned());
        let view = Self::from_parts(
            Service::ask(&["peers"]).ok(),
            file("edgeFile").as_deref(),
            candidates.as_deref(),
        );
        view.with_pool(&Service::ask(&["pooled"]).unwrap_or_default())
    }

    /// `peers` is the answer's words (name, url, key, repeated), `None`
    /// when the service did not answer.
    #[must_use]
    pub fn from_parts(
        peers: Option<Vec<String>>,
        edge: Option<&[u8]>,
        candidates: Option<&str>,
    ) -> Self {
        let edge: Value = edge
            .and_then(|b| serde_json::from_slice(b).ok())
            .unwrap_or(Value::Null);
        let moved: Vec<&str> = candidates.unwrap_or("").lines().map(str::trim).collect();
        let on = peers.is_some();
        let words = peers.unwrap_or_default();
        let peers = words
            .as_chunks::<3>()
            .0
            .iter()
            .map(|[name, url, key]| Peer {
                name: name.clone(),
                url: url.clone(),
                key: key.clone(),
                moved: moved.contains(&key.as_str()),
            })
            .collect();
        let key = edge["key"]
            .as_str()
            .filter(|k| k.len() == 64 && k.bytes().all(|b| b.is_ascii_hexdigit()))
            .map(String::from);
        Self {
            on,
            standby: edge["standby"].as_bool().unwrap_or(false),
            key,
            peers,
            pool: Vec::new(),
        }
    }

    /// With the boxes the gateway listed: name, url and key, repeated.
    #[must_use]
    pub fn with_pool(self, words: &[String]) -> Self {
        let boxes = words.as_chunks::<3>().0.iter();
        let pool = boxes.map(|[name, _, key]| Listed {
            name: name.clone(),
            key: key.clone(),
        });
        Self {
            pool: pool.collect(),
            ..self
        }
    }

    #[must_use]
    pub fn json(&self) -> Value {
        let peers: Vec<Value> = self
            .peers
            .iter()
            .map(|p| json!({ "name": p.name, "url": p.url, "key": p.key, "moved": p.moved }))
            .collect();
        let pool = self.pool.iter();
        let pool: Vec<Value> = pool
            .map(|one| json!({ "name": one.name, "key": one.key }))
            .collect();
        json!({
            "on": self.on, "standby": self.standby, "key": self.key,
            "peers": peers, "pool": pool,
        })
    }
}
