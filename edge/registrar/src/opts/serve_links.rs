//! How `serve` links to other edges and the outer world: ECH, the
//! secondary cluster, the official cluster and its peers, and the uplink.

use miette::{miette, Result};

use super::{arg, args_all, parse_dur, req, ServeOpts};

/// `serve --ech-key-file FILE --ech-public-name NAME`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EchOpts {
    /// RFC 9934 PEM, made on the first start, read by the TLS front.
    pub key_file: String,
    /// The name the outer handshake shows: the edge's own domain.
    pub public_name: String,
}

impl ServeOpts {
    pub(super) fn ech(rest: &[String]) -> Result<Option<EchOpts>> {
        Ok(
            match (arg(rest, "--ech-key-file"), arg(rest, "--ech-public-name")) {
                (None, None) => None,
                (Some(key_file), Some(public_name)) => Some(EchOpts {
                    key_file: key_file.to_string(),
                    public_name: public_name.to_string(),
                }),
                _ => return Err(miette!("--ech-key-file and --ech-public-name go together")),
            },
        )
    }

    pub(super) fn secondary(rest: &[String]) -> Result<Option<crate::secondary::SecondaryOpts>> {
        Ok(match arg(rest, "--secondary-file") {
            None => None,
            Some(file) => Some(crate::secondary::SecondaryOpts {
                file: file.to_string(),
                self_url: req(rest, "--secondary-self-url")?
                    .trim_end_matches('/')
                    .to_string(),
                self_tunnel: req(rest, "--secondary-self-tunnel")?.to_string(),
                interval: parse_dur(arg(rest, "--secondary-interval").unwrap_or("10s"))?,
            }),
        })
    }

    pub(super) fn official_cluster(rest: &[String]) -> Result<Option<String>> {
        Ok(match arg(rest, "--official-cluster") {
            None => None,
            Some(c) if crate::relay::dns_label(c) => Some(c.to_string()),
            Some(c) => return Err(miette!("--official-cluster {c:?} is not a DNS label")),
        })
    }

    pub(super) fn official_peers(rest: &[String]) -> Result<Vec<crate::official::OfficialPeer>> {
        let peers = args_all(rest, "--official-peer")
            .into_iter()
            .map(|p| {
                crate::official::OfficialPeer::parse(p).map_err(|e| miette!("--official-peer {e}"))
            })
            .collect::<Result<Vec<_>>>()?;
        if peers.len() > crate::official::MAX_OFFICIALS {
            return Err(miette!(
                "more than {} --official-peer flags",
                crate::official::MAX_OFFICIALS
            ));
        }
        Ok(peers)
    }

    pub(super) fn uplink(rest: &[String]) -> Result<Option<crate::relay::UplinkOpts>> {
        Ok(match arg(rest, "--uplink-file") {
            None => None,
            Some(file) => Some(crate::relay::UplinkOpts {
                file: file.to_string(),
                tunnel_config: arg(rest, "--uplink-tunnel-config")
                    .unwrap_or("/etc/losos-tunnel/uplink.json")
                    .to_string(),
                interval: parse_dur(arg(rest, "--uplink-interval").unwrap_or("30s"))?,
            }),
        })
    }
}
