//! One `--market-usdc` flag: a comma list of `key=value` for one network,
//! checked against the networks the flags before it named.

use std::collections::BTreeMap;

use miette::{miette, Result};

use crate::stablecoin::{Family, Network, UsdcChain, UsdcOpts, NETWORKS};

impl UsdcChain {
    /// The chain `spec` names; `before` are the chains already parsed.
    pub(super) fn from_spec(spec: &str, before: &[Self]) -> Result<Self> {
        let mut fields = BTreeMap::new();
        for part in spec.split(',') {
            let Some((k, v)) = part.split_once('=') else {
                return Err(miette!(
                    "bad --market-usdc {spec:?}; expected key=value pairs"
                ));
            };
            if fields.insert(k, v).is_some() {
                return Err(miette!("--market-usdc {spec:?} names {k} twice"));
            }
        }
        if let Some(unknown) = fields
            .keys()
            .find(|k| !matches!(**k, "network" | "rpc" | "pay" | "treasury" | "genesis"))
        {
            return Err(miette!("--market-usdc does not take {unknown}"));
        }
        let key = fields
            .get("network")
            .copied()
            .ok_or_else(|| miette!("--market-usdc {spec:?} has no network"))?;
        let names: Vec<&str> = NETWORKS.iter().map(Network::key).collect();
        let network = crate::stablecoin::network(key).ok_or_else(|| {
            miette!(
                "--market-usdc network {key:?} is not one of {}",
                names.join(", ")
            )
        })?;
        if before.iter().any(|c| c.network().key() == key) {
            return Err(miette!("--market-usdc names {key} twice"));
        }
        if before
            .first()
            .is_some_and(|c| c.network().test() != network.test())
        {
            return Err(miette!(
                "--market-usdc mixes test and live networks; one edge settles in one mode"
            ));
        }
        let rpc = UsdcOpts::credential(
            "--market-usdc rpc",
            fields
                .get("rpc")
                .copied()
                .ok_or_else(|| miette!("--market-usdc {key} has no rpc"))?,
        )?;
        let treasury = fields
            .get("treasury")
            .copied()
            .ok_or_else(|| miette!("--market-usdc {key} has no treasury"))?;
        match network.family() {
            Family::Evm => Self::evm(network, rpc, treasury, &fields),
            Family::Solana => Self::solana(network, rpc, treasury, &fields),
        }
    }

    /// An EVM network: the escrow and the treasury are `0x` addresses.
    fn evm(
        network: &'static Network,
        rpc: String,
        treasury: &str,
        fields: &BTreeMap<&str, &str>,
    ) -> Result<Self> {
        let key = network.key();
        let pay = fields
            .get("pay")
            .copied()
            .ok_or_else(|| miette!("--market-usdc {key} has no pay"))?;
        let Some(pay) = crate::stablecoin::normalize_address(pay) else {
            return Err(miette!("--market-usdc {key} pay is not an 0x address"));
        };
        let Some(treasury) = crate::stablecoin::normalize_address(treasury) else {
            return Err(miette!("--market-usdc {key} treasury is not an 0x address"));
        };
        if pay == treasury {
            return Err(miette!("--market-usdc {key} pay and treasury must differ"));
        }
        if fields.contains_key("genesis") {
            return Err(miette!("--market-usdc genesis is for Solana networks"));
        }
        Ok(Self::build()
            .network(network)
            .rpc_file(rpc)
            .pay(Some(pay))
            .treasury(treasury)
            .genesis(None)
            .done())
    }

    /// A Solana network: `pay` is the escrow program, or absent for an edge
    /// that pays sellers directly.
    fn solana(
        network: &'static Network,
        rpc: String,
        treasury: &str,
        fields: &BTreeMap<&str, &str>,
    ) -> Result<Self> {
        let key = network.key();
        let pay = fields
            .get("pay")
            .map(|p| {
                crate::solana::normalize_address(p).ok_or_else(|| {
                    miette!("--market-usdc {key} pay is not the escrow program's address")
                })
            })
            .transpose()?;
        let Some(treasury) = crate::solana::normalize_address(treasury) else {
            return Err(miette!(
                "--market-usdc {key} treasury is not a Solana address"
            ));
        };
        // A local validator has its own genesis. Only a test network may
        // name one, so a live edge always checks mainnet's.
        let genesis = match fields.get("genesis") {
            None => None,
            Some(_) if !network.test() => {
                return Err(miette!(
                    "--market-usdc {key} genesis is only for test networks"
                ));
            }
            Some(g) => Some(
                crate::solana::normalize_address(g)
                    .ok_or_else(|| miette!("--market-usdc {key} genesis is not a hash"))?,
            ),
        };
        if pay.as_deref() == Some(treasury.as_str()) {
            return Err(miette!("--market-usdc {key} pay and treasury must differ"));
        }
        Ok(Self::build()
            .network(network)
            .rpc_file(rpc)
            .pay(pay)
            .treasury(treasury)
            .genesis(genesis)
            .done())
    }
}
