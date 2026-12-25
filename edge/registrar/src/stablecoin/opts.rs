//! Which networks an edge takes USDC on.

use super::{ens_chain, Family, UsdcChain, UsdcOpts, UsdcPublic};

impl UsdcOpts {
    #[must_use]
    pub fn test(&self) -> bool {
        self.chains.first().is_some_and(|c| c.network.test)
    }

    #[must_use]
    pub fn chain(&self, key: &str) -> Option<&UsdcChain> {
        self.chains.iter().find(|c| c.network.key == key)
    }

    #[must_use]
    pub fn has(&self, family: Family) -> bool {
        self.chains.iter().any(|c| c.network.family == family)
    }

    /// Whether a Solana network here holds payments in the escrow program.
    #[must_use]
    pub fn solana_escrowed(&self) -> bool {
        self.chains
            .iter()
            .any(|c| c.network.family == Family::Solana && c.pay.is_some())
    }

    /// The chain id an EVM payout signature names: the first EVM chain's. The
    /// address is the same on every EVM chain, so one signature covers them.
    #[must_use]
    pub fn payout_chain_id(&self) -> Option<u64> {
        self.chains.iter().find_map(|c| c.network.chain_id)
    }

    /// The network key a Solana payout signature names.
    #[must_use]
    pub fn payout_solana(&self) -> Option<&'static str> {
        self.chains
            .iter()
            .find(|c| c.network.family == Family::Solana)
            .map(|c| c.network.key)
    }

    #[must_use]
    pub fn public(&self) -> UsdcPublic {
        UsdcPublic {
            test: self.test(),
            chain_id: self.payout_chain_id(),
            solana: self.payout_solana(),
            chains: self.chains.iter().map(UsdcChain::public).collect(),
            ens_chain_id: self.ens_rpc_file.as_ref().map(|_| ens_chain(self.test())),
            prices: std::collections::BTreeMap::new(),
            onramp: None,
        }
    }
}
