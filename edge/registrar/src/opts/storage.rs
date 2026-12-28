//! The flags about storage the market sells, as [`Links`].

use miette::{miette, Result};

use super::{arg, parse_range};
use crate::storage::Links;

impl Links {
    /// `--market-storage-port-range` and `--market-tunnel-server`, the
    /// address `tunnel-server --listen` was given.
    pub(super) fn parse(args: &[String]) -> Result<Self> {
        let mut links = Self::default();
        if let Some(ports) = arg(args, "--market-storage-port-range") {
            links.set_ports(parse_range(ports)?);
        }
        if let Some(raw) = arg(args, "--market-tunnel-server") {
            let bad = |_| miette!("bad --market-tunnel-server {raw:?}; expected address:port");
            links.set_tunnel(raw.parse().map_err(bad)?);
        }
        Ok(links)
    }
}
