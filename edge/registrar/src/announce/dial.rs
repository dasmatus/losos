//! The announcer's HTTP client, and where it may take this box's token: to
//! an `https://` registrar anywhere, and over plain `http://`, which is how a
//! gateway on the owner's own network announces itself, only to an address
//! on this box's network. Further out the token would travel in cleartext.

use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;

use miette::{miette, Context, IntoDiagnostic, Result};
use reqwest::dns::{Addrs, Name, Resolve, Resolving};
use tracing::warn;

use super::{CONNECT_TIMEOUT, REQUEST_TIMEOUT};
use crate::action::Action;

/// Makes the client for one registrar URL.
pub(super) struct Dialer;

impl Dialer {
    /// The client for the registrar at `base`.
    pub(super) fn client(base: &str) -> Result<reqwest::Client> {
        let url = reqwest::Url::parse(base)
            .into_diagnostic()
            .context("the registrar URL does not parse")?;
        let builder = reqwest::Client::builder()
            .timeout(REQUEST_TIMEOUT)
            .connect_timeout(CONNECT_TIMEOUT)
            // Identifies the appliance side in the edge's access log; an
            // unlabelled client is indistinguishable from a scanner.
            .user_agent(concat!("losos-registrar/", env!("CARGO_PKG_VERSION")));
        let builder = match url.scheme() {
            // A redirect cannot take the token to cleartext either.
            "https" => builder.https_only(true),
            "http" => {
                Self::check_literal(&url)?;
                warn!(
                    target: Action::Announce.target(),
                    "the registrar at {} is not https; the appliance token crosses this network in cleartext",
                    url.host_str().unwrap_or_default(),
                );
                // No redirect and no proxy: either would take the token to
                // an address the resolver never sees.
                builder
                    .redirect(reqwest::redirect::Policy::none())
                    .no_proxy()
                    .dns_resolver(Arc::new(NearbyResolver))
            }
            other => return Err(miette!("the registrar URL is {other}://, not https://")),
        };
        builder
            .build()
            .into_diagnostic()
            .context("build HTTP client")
    }

    /// Refuses a URL whose host is an address outside this box's network. A
    /// name is judged by [`NearbyResolver`] on every connection instead.
    fn check_literal(url: &reqwest::Url) -> Result<()> {
        let host = url.host_str().unwrap_or_default();
        let bare = host.trim_start_matches('[').trim_end_matches(']');
        match bare.parse::<IpAddr>() {
            Ok(ip) if !Nearby::holds(ip) => Err(miette!(
                "the registrar at {host} is not on this box's network, so its URL must be https://"
            )),
            _ => Ok(()),
        }
    }
}

/// The addresses that count as this box's own network.
pub(super) struct Nearby;

impl Nearby {
    /// Whether `ip` is loopback, private, link-local, or on a network one of
    /// this machine's interfaces is attached to.
    pub(super) fn holds(ip: IpAddr) -> bool {
        let ip = ip.to_canonical();
        let private = match ip {
            IpAddr::V4(ip) => ip.is_loopback() || ip.is_private() || ip.is_link_local(),
            IpAddr::V6(ip) => {
                ip.is_loopback() || ip.is_unique_local() || ip.is_unicast_link_local()
            }
        };
        private || Self::on_link(ip)
    }

    fn on_link(ip: IpAddr) -> bool {
        if_addrs::get_if_addrs()
            .unwrap_or_default()
            .iter()
            .any(|link| match (&link.addr, ip) {
                (if_addrs::IfAddr::V4(own), IpAddr::V4(ip)) => {
                    own.netmask.to_bits() != 0
                        && (own.ip.to_bits() ^ ip.to_bits()) & own.netmask.to_bits() == 0
                }
                (if_addrs::IfAddr::V6(own), IpAddr::V6(ip)) => {
                    own.netmask.to_bits() != 0
                        && (own.ip.to_bits() ^ ip.to_bits()) & own.netmask.to_bits() == 0
                }
                _ => false,
            })
    }

    /// The addresses of `found` on this box's network, or why there are none.
    pub(super) fn keep(name: &str, found: Vec<SocketAddr>) -> std::io::Result<Vec<SocketAddr>> {
        let near: Vec<SocketAddr> = found
            .into_iter()
            .filter(|address| Self::holds(address.ip()))
            .collect();
        if near.is_empty() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::PermissionDenied,
                format!(
                    "{name} is not on this box's network, so the registrar URL must be https://"
                ),
            ));
        }
        Ok(near)
    }
}

/// Resolves a name to its addresses on this box's own network only.
struct NearbyResolver;

impl Resolve for NearbyResolver {
    fn resolve(&self, name: Name) -> Resolving {
        Box::pin(async move {
            let name = name.as_str();
            let found = tokio::net::lookup_host((name, 0)).await?.collect();
            let near = Nearby::keep(name, found).inspect_err(|why| {
                warn!(target: Action::Announce.target(), "not dialled: {why}");
            })?;
            Ok(Box::new(near.into_iter()) as Addrs)
        })
    }
}

#[cfg(test)]
mod tests;
