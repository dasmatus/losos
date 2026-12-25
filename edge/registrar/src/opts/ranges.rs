//! The ranges of the edge's loopback ports, which may not share one.

use miette::{miette, Result};

use crate::market::MarketOpts;

/// Everything the edge listens on loopback for, one port per box or order.
pub(super) struct Ranges<'a> {
    /// `--port-range`: a port for each box.
    pub(super) tunnel: (u16, u16),
    pub(super) market: Option<&'a MarketOpts>,
    /// `--llm-port-range`: a port for each box that lends memory.
    pub(super) models: Option<(u16, u16)>,
}

impl Ranges<'_> {
    /// # Errors
    /// Two of the ranges share a port.
    pub(super) fn apart(&self) -> Result<()> {
        let machines = self.market.and_then(|market| market.vms.as_ref());
        let all = [
            ("--port-range", Some(self.tunnel)),
            ("--llm-port-range", self.models),
            ("--vm-port-range", machines.map(|vms| vms.edge_ports)),
            (
                "--market-storage-port-range",
                self.market.map(|market| market.storage.ports),
            ),
        ];
        let used: Vec<_> = all
            .into_iter()
            .filter_map(|(flag, ports)| Some((flag, ports?)))
            .collect();
        for (at, (flag, (low, high))) in used.iter().enumerate() {
            for (other, (from, to)) in &used[at + 1..] {
                if from <= high && low <= to {
                    return Err(miette!(
                        "{flag} {low}-{high} and {other} {from}-{to} share a port"
                    ));
                }
            }
        }
        Ok(())
    }
}
