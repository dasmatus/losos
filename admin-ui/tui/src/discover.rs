//! Boxes on the LAN, through mDNS / DNS-SD: every box announces
//! `_losos._tcp` with its host name as the instance, port 80 and its
//! release tag in TXT (modules/configuration.nix). The same record LosOS
//! Desktop and the Expo app (src/api/discovery.ts) browse.
//!
//! An edge announces `_losos-edge._tcp` instead, which [`Edge`] asks for on
//! its own. Being found trusts nothing: [`crate::app::Client`] hands the
//! list to the app, which probes each box and signs in with LosOS Login
//! exactly as for a typed address.
//!
//! std only: one PTR query from an ephemeral port (a one-shot query, RFC
//! 6762 section 6.7, so responders answer by unicast and no multicast
//! membership is needed), and a small, bounds-checked reader of what comes
//! back.

mod answer;
mod browse;
mod edge;
mod reader;

use answer::Answer;
pub use browse::Browse;
pub use edge::Edge;
pub(crate) use reader::Reader;
use std::net::IpAddr;

use serde::Serialize;

/// The browse name, without the trailing dot.
pub const SERVICE: &str = "_losos._tcp.local";

/// One box that answered.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, losos_fields::Fields)]
#[fields(get(url, version))]
#[serde(rename_all = "camelCase")]
pub struct Found {
    /// The instance label: the box's host name.
    name: String,
    /// `https://<host>.local`, where the app reaches it.
    url: String,
    /// The release tag from TXT `version=`.
    version: Option<String>,
    addresses: Vec<IpAddr>,
}

/// The query: one question, `_losos._tcp.local` PTR, class IN with the
/// unicast-response bit.
#[must_use]
pub fn query() -> Vec<u8> {
    Answer::query(SERVICE)
}

/// The boxes a response names; empty for a query, anything malformed or
/// records of any other service.
#[must_use]
pub fn parse(packet: &[u8]) -> Vec<Found> {
    Answer::read(packet, SERVICE)
        .into_iter()
        .map(|answer| Found {
            url: format!("https://{}", answer.host()),
            version: answer.text("version").map(str::to_string),
            addresses: answer.addresses().clone(),
            name: answer.into_name(),
        })
        .collect()
}

/// `more` into `into`: one entry per name, what either knew kept, sorted.
pub fn merge(into: &mut Vec<Found>, more: Vec<Found>) {
    for f in more {
        match into.iter_mut().find(|g| g.name == f.name) {
            Some(g) => {
                if g.version.is_none() {
                    g.version = f.version;
                }
                for ip in f.addresses {
                    if !g.addresses.contains(&ip) {
                        g.addresses.push(ip);
                    }
                }
            }
            None => into.push(f),
        }
    }
    into.sort_by(|a, b| a.name.cmp(&b.name));
}

#[cfg(test)]
mod tests;
