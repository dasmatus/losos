//! The networks the edge names, and the chain calls the box relays to them.
//! The registrar allowlists the same calls.

/// The network an operation names, if it names one.
#[derive(Debug, Clone, Copy, losos_fields::Fields)]
#[fields(names(value), new)]
pub(crate) struct Network<'a>(Option<&'a str>);

impl Network<'_> {
    /// A key the edge names (`base-sepolia`, `solana-devnet`), `ens`, or
    /// none. The edge decides which exist; the box only keeps the shape sane.
    pub(crate) fn is_well_formed(self) -> bool {
        self.0.is_none_or(|key| {
            (1..=32).contains(&key.len())
                && key
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        })
    }

    pub(crate) fn is_solana(self) -> bool {
        self.0.is_some_and(|key| key.starts_with("solana"))
    }

    /// Whether the box relays `method` to this network.
    pub(crate) fn relays(self, method: &str) -> bool {
        if self.is_solana() {
            ChainMethod::is_solana(method)
        } else {
            ChainMethod::is_evm(method) || (self.0 == Some("ens") && ChainMethod::is_ens(method))
        }
    }
}

/// The chain calls a wallet makes.
struct ChainMethod;

impl ChainMethod {
    /// `eth_getTransactionByHash` is here because the wallet's receipt wait
    /// asks for a transaction not yet in a block: refusing it failed every
    /// payment after the money moved.
    fn is_evm(method: &str) -> bool {
        matches!(
            method,
            "eth_blockNumber"
                | "eth_call"
                | "eth_chainId"
                | "eth_estimateGas"
                | "eth_feeHistory"
                | "eth_gasPrice"
                | "eth_getBalance"
                | "eth_getBlockByNumber"
                | "eth_getCode"
                | "eth_getTransactionByHash"
                | "eth_getTransactionCount"
                | "eth_getTransactionReceipt"
                | "eth_maxPriorityFeePerGas"
                | "eth_sendRawTransaction"
                | "net_version"
        )
    }

    /// The registrar's list (`edge/registrar/src/solana.rs`).
    fn is_solana(method: &str) -> bool {
        matches!(
            method,
            "getAccountInfo"
                | "getBalance"
                | "getBlockHeight"
                | "getFeeForMessage"
                | "getGenesisHash"
                | "getLatestBlockhash"
                | "getMinimumBalanceForRentExemption"
                | "getSignatureStatuses"
                | "getSlot"
                | "getTokenAccountBalance"
                | "getTokenAccountsByOwner"
                | "getTransaction"
                | "isBlockhashValid"
                | "sendTransaction"
                | "simulateTransaction"
        )
    }

    /// The registrar's `stablecoin::ENS_CCIP_METHOD`: an ENS lookup's
    /// offchain step (EIP-3668), which goes to ENS's gateway through the
    /// edge's ENS endpoint, never to a payment network.
    fn is_ens(method: &str) -> bool {
        method == "ens_ccipRead"
    }
}
