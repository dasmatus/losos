//! One overlay network as Docker describes it.

use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::net::IpAddr;
use serde_json::Value;

/// An overlay network this daemon takes part in.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get)]
pub struct Network {
    name: String,
    /// The LAN addresses of the boxes on it, this one's too.
    boxes: Vec<IpAddr>,
}

impl Network {
    /// Read `GET /networks/<id>`.
    #[must_use]
    pub fn parse(seen: &Value) -> Self {
        let boxes = seen["Peers"].as_array().into_iter().flatten();
        Self {
            name: seen["Name"].as_str().unwrap_or_default().to_string(),
            boxes: boxes
                .filter_map(|peer| peer["IP"].as_str()?.parse().ok())
                .collect(),
        }
    }
}

#[cfg(test)]
#[path = "network_tests.rs"]
mod tests;
