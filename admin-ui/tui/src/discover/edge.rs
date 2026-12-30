//! Edges on the LAN: each announces `_losos-edge._tcp` with the address of
//! its registrar in TXT `url=` (modules/edge.nix).

use super::Answer;

/// One edge that answered. Announced is not trusted: its address is held to
/// this network, and what it answers never opens a box the app did not find.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(name, url), new)]
pub struct Edge {
    /// The instance label: the edge's host name.
    name: String,
    /// `http(s)://<host>[:port]`, no path.
    url: String,
}

impl Edge {
    fn service() -> &'static str {
        "_losos-edge._tcp.local"
    }

    /// The query for every edge.
    #[must_use]
    pub fn query() -> Vec<u8> {
        Answer::query(Self::service())
    }

    /// The edges a response names, without those whose address leads away
    /// from this network.
    #[must_use]
    pub fn parse(packet: &[u8]) -> Vec<Self> {
        Answer::read(packet, Self::service())
            .into_iter()
            .filter_map(|answer| {
                let url = Self::local(answer.text("url")?)?;
                let name = answer.into_name();
                Some(Self { name, url })
            })
            .collect()
    }

    /// `raw` as a bare address on this network.
    fn local(raw: &str) -> Option<String> {
        let url = crate::vault::normalize_url(raw).ok()?;
        let parsed = url::Url::parse(&url).ok()?;
        let near = match parsed.host()? {
            url::Host::Domain(name) => name.strip_suffix(".local").is_some(),
            url::Host::Ipv4(ip) => ip.is_private(),
            url::Host::Ipv6(ip) => ip.is_unique_local(),
        };
        (near && parsed.path() == "/").then_some(url)
    }
}

#[cfg(test)]
mod tests;
