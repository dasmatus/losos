//! An edge as its health answer describes it.

use super::{dns_label, plain_endpoint, plain_http_url, Described, OfficialPeer, MAX_OFFICIALS};
use alloc::string::ToString;
use serde_json::Value;

impl Described {
    /// Read an edge's `GET /cluster/secondary` answer. `None` for anything that
    /// is not the shape the registrar writes, which leaves the edge classified
    /// by where it was found. Names are kept only when they are DNS labels: they
    /// go into an env file and onto the admin page.
    #[must_use]
    pub fn parse_described(body: &str) -> Option<Described> {
        let v: Value = serde_json::from_str(body).ok()?;
        let role = v.get("role")?.as_str()?;
        let label = |key: &str| {
            v.get(key)
                .and_then(Value::as_str)
                .filter(|s| dns_label(s))
                .map(str::to_string)
        };
        let officials = v
            .get("officials")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|o| {
                let peer = OfficialPeer {
                    cluster: o.get("cluster")?.as_str()?.to_string(),
                    url: o.get("url")?.as_str()?.trim_end_matches('/').to_string(),
                    tunnel: o.get("tunnel")?.as_str()?.to_string(),
                };
                (dns_label(&peer.cluster)
                    && plain_http_url(&peer.url)
                    && plain_endpoint(&peer.tunnel))
                .then_some(peer)
            })
            .take(MAX_OFFICIALS)
            .collect();
        Some(Described {
            gateway: role == "gateway",
            cluster: label("cluster"),
            member: label("member"),
            official_cluster: label("officialCluster"),
            officials,
        })
    }
}
