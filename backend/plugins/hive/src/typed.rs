//! `POST /api/hive/pair`'s body: the other box's address and the code it
//! shows, as the owner typed them.

use alloc::{format, string::String};
use serde_json::Value;

/// The address as the service's `pair-type` takes it, and the code.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get)]
pub struct Typed {
    url: String,
    code: String,
}

/// The pairing code's shape (`backend/hivemind-server-core/src/pairing.rs`).
#[derive(Debug, Clone, Copy)]
enum Shape {
    CodeLength,
    LinkPort,
    LongestHost,
}

impl Shape {
    fn value(self) -> usize {
        match self {
            Self::CodeLength => 20,
            Self::LinkPort => 2334,
            Self::LongestHost => 253,
        }
    }
}

impl Typed {
    /// `{address, code}`, or `None` when either is not of its shape.
    #[must_use]
    pub fn from_body(body: &Value) -> Option<Self> {
        Some(Self {
            url: Self::read_url(body["address"].as_str()?)?,
            code: Self::read_code(body["code"].as_str()?)?,
        })
    }

    /// A box name, `name:port` or a `ws://`/`wss://` address; a bare
    /// name gets hivemind's LAN port.
    fn read_url(typed: &str) -> Option<String> {
        let typed = typed.trim();
        let (scheme, rest) = match typed.split_once("://") {
            Some((s @ ("ws" | "wss"), rest)) => (s, rest),
            Some(_) => return None,
            None => ("ws", typed),
        };
        let host = rest.trim_end_matches('/');
        let ok = |b: u8| b.is_ascii_alphanumeric() || b".-:[]".contains(&b);
        if host.is_empty() || host.len() > Shape::LongestHost.value() || !host.bytes().all(ok) {
            return None;
        }
        let has_port = host.rsplit_once(':').is_some_and(|(h, p)| {
            !h.is_empty()
                && !h.ends_with(':')
                && p.bytes().all(|b| b.is_ascii_digit())
                && !p.is_empty()
        });
        Some(if has_port {
            format!("{scheme}://{host}")
        } else {
            format!("{scheme}://{host}:{}", Shape::LinkPort.value())
        })
    }

    /// The code without spaces or dashes, lower case, from the code alphabet.
    fn read_code(typed: &str) -> Option<String> {
        let code: String = typed
            .chars()
            .filter(|c| !c.is_whitespace() && *c != '-')
            .map(|c| c.to_ascii_lowercase())
            .collect();
        let alphabet = "abcdefghijkmnpqrstuvwxyz23456789";
        (code.len() == Shape::CodeLength.value() && code.chars().all(|c| alphabet.contains(c)))
            .then_some(code)
    }
}
