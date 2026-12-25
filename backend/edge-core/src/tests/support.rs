//! The edges, replies and texts the tests share.

use super::sample::Sample;
use crate::{DisabledGateway, Lan, Present, Resolved, VarlinkReply};
use losos_edge_path::{choose_path, Advert, Edge, EdgePath, Gateway, PathRule, Source, Tier};
use serde_json::{json, Value};
use std::net::IpAddr;
use std::string::String;
use std::string::ToString;
use std::vec::Vec;

pub(super) fn lan_edge(url: &str, official: bool) -> Edge {
    Edge::build()
        .name("office".into())
        .url(url.into())
        .source(Source::Lan)
        .official(official)
        .gateway(None)
        .tunnel(Some("192.168.1.2:2333".into()))
        .on_network(true)
        .tier(Tier::Secondary)
        .cluster(None)
        .member(None)
        .official_cluster(None)
        .latency_ms(None)
        .version(None)
        .done()
}

pub(super) fn ip(s: &str) -> IpAddr {
    s.parse().unwrap()
}

/// A `ResolveService` reply's parameters for one SRV record on `host`,
/// with `addresses` as resolved encodes them and `txt` left out when
/// empty, as resolved leaves it out.
pub(super) fn resolved(host: &str, port: u16, addresses: &[&str], txt: &[&str]) -> Value {
    let addresses: Vec<Value> = addresses
        .iter()
        .map(|a| match a.parse::<IpAddr>().unwrap() {
            IpAddr::V4(v4) => {
                json!({"ifindex": 2, "family": 2, "address": v4.octets()})
            }
            IpAddr::V6(v6) => {
                json!({"ifindex": 2, "family": 10, "address": v6.octets()})
            }
        })
        .collect();
    let mut reply = json!({
        "services": [{"priority": 0, "weight": 0, "port": port,
                      "hostname": host, "addresses": addresses}],
        "canonical": {"name": "x", "type": Lan::ServiceType.as_str(), "domain": "local"},
        "flags": 0
    });
    if !txt.is_empty() {
        reply["txt"] = json!(txt);
    }
    reply
}

/// The whole pure path of a browse: the browse reply, the instances it
/// leaves to resolve, and each one's resolve reply, as `io_backend.rs`
/// runs them.
pub(super) fn browse() -> Vec<Advert> {
    let mut present = Present::new();
    present.apply(
        &VarlinkReply::parse(Sample::BrowseReply.as_str().as_bytes())
            .unwrap()
            .into_parameters(),
    );
    let resolve = VarlinkReply::parse(Sample::ResolveReply.as_str().as_bytes())
        .unwrap()
        .into_parameters();
    present
        .to_resolve()
        .iter()
        .filter_map(|i| Resolved::advert(i.name(), &resolve))
        .collect()
}

pub(super) fn disabled_entry() -> DisabledGateway {
    DisabledGateway::build()
        .url(Sample::GatewayUrl.as_str().into())
        .ek_id("000b".to_string() + &"aa".repeat(32))
        .fingerprint("ABCDEF0123456789ABCDEF0123456789ABCDEF01".into())
        .code("tainted".into())
        .reason("the gateway's settings or state changed after it booted (PCR 15)".into())
        .since(1_900_000_000)
        .done()
}

/// A gateway edge's resolve reply, with the `tunnel=` record and the
/// other TXT strings `losos.edgeGateway.lan.advertise` publishes.
pub(super) fn gateway(tunnel: &str) -> Vec<Advert> {
    let reply = resolved(
        "gw.local",
        8443,
        &["192.168.1.2"],
        &[
            "url=http://gw.local:8443",
            &format!("tunnel={tunnel}"),
            "enrol=open",
            "txtvers=1",
        ],
    );
    Resolved::advert("gateway", &reply).into_iter().collect()
}

pub(super) fn route(
    edges: &[Edge],
    member_of: Option<&str>,
    current: Option<&str>,
    hold: Option<&EdgePath>,
) -> (Option<EdgePath>, Option<String>) {
    let chosen = choose_path(
        edges,
        &PathRule::build()
            .member_of(member_of)
            .current(current)
            .hold(hold)
            .seed("box")
            .bans(None)
            .done(),
    );
    (chosen.path().clone(), chosen.into_cluster())
}

pub(super) fn gw(cluster: &str, member: &str) -> Edge {
    Edge::build()
        .name(member.into())
        .url(format!("http://{member}.local:8443"))
        .source(Source::Lan)
        .official(false)
        .gateway(None)
        .tunnel(Some(format!("{member}.local:2333")))
        .on_network(true)
        .tier(Tier::Secondary)
        .cluster(Some(cluster.into()))
        .member(Some(member.into()))
        .official_cluster(None)
        .latency_ms(None)
        .version(None)
        .done()
}

pub(super) fn official_edge() -> Edge {
    Edge::build()
        .name("edge".into())
        .url("https://edge.losos.cfd".into())
        .source(Source::Configured)
        .official(true)
        .gateway(None)
        .tunnel(Some("edge.losos.cfd:2333".into()))
        .on_network(true)
        .tier(Tier::Tertiary)
        .cluster(None)
        .member(None)
        .official_cluster(None)
        .latency_ms(None)
        .version(None)
        .done()
}

pub(super) fn trusted() -> Gateway {
    Gateway::Trusted {
        owner: "Owner <o@example.test>".into(),
        fingerprint: "AB".into(),
        image: "gateway".into(),
        tls_key: String::new(),
    }
}
