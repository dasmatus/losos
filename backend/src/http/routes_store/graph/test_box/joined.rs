//! A box that joined an edge gateway, and calls as that gateway makes them.

use serde_json::json;

use super::TestBox;
use crate::edge::EdgeStatus;

/// What the gateway of these tests is known by.
#[derive(Clone, Copy)]
pub(in crate::http) enum Gateway {
    Url,
    Token,
}

impl Gateway {
    pub(in crate::http) fn text(self) -> &'static str {
        match self {
            Gateway::Url => "http://office.local:8443",
            Gateway::Token => "the-boxs-own-token",
        }
    }
}

impl TestBox {
    /// One the gateway manages, and in its reach.
    pub(in crate::http) fn joined(name: &str) -> TestBox {
        let url = Gateway::Url.text();
        let link = json!({
            "name": "office", "url": url, "source": "lan", "onNetwork": true,
            "tunnel": "192.168.1.2:2333", "tier": "secondary",
        });
        let status: EdgeStatus = serde_json::from_value(json!({
            "reachable": true, "lan_searched": true, "edges": [link], "path": link,
        }))
        .unwrap();
        let state = json!({ "mode": "local", "sharing": false, "managed_by": url });
        // One file for every test of this process: the variable is shared.
        let token = format!("losos-proxy-token-{}", std::process::id());
        let token = std::env::temp_dir().join(token);
        std::fs::write(&token, Gateway::Token.text()).unwrap();
        std::env::set_var("LOSOS_PROXY_TOKEN_FILE", &token);
        TestBox::start(name, &state, |backend| backend.seen_edges(status))
    }

    /// The gateway's own call.
    pub(in crate::http) fn edge() -> [(String, String); 3] {
        TestBox::edge_with(Gateway::Token.text())
    }

    /// What nginx's `losos-manage` server sends, with the edge's `token`.
    pub(in crate::http) fn edge_with(token: &str) -> [(String, String); 3] {
        let by = ("X-Losos-Edge-By", "eva");
        [("X-Losos-Via-Edge", "1"), ("X-Losos-Edge", token), by]
            .map(|(name, value)| (name.to_string(), value.to_string()))
    }
}
