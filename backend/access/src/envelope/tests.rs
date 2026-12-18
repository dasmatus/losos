use super::*;

struct World {
    host: HostKey,
    owner: HostKey,
    stranger: HostKey,
    ring: Keyring,
}

fn world() -> World {
    let host = HostKey::generate("LosOS box test").unwrap();
    let owner = HostKey::generate("Owner <owner@example.com>").unwrap();
    let stranger = HostKey::generate("Stranger <s@example.com>").unwrap();
    let ring = Keyring::parse(owner.armored_public()).unwrap();
    World {
        host,
        owner,
        stranger,
        ring,
    }
}

fn request(w: &World, now: i64, nonce: &str) -> Request {
    Request {
        v: 1,
        host: w.host.fingerprint().to_string(),
        token: "losos_pat_00000000_0000000000000000000000000000000000000000".into(),
        method: "GET".into(),
        path: "/api/state".into(),
        ts: now,
        nonce: nonce.into(),
        body: serde_json::Value::Null,
    }
}

/// A fresh nonce, as a client makes one.
fn fresh_nonce() -> String {
    hex::encode(rand::random::<[u8; 16]>())
}

mod calls;
mod restart;
