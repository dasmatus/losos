//! The operations lososd relays to the edge's market, one [`Op`] each.

use alloc::string::String;

use serde_json::Value;

use crate::{ChatAsk, Compute, HardwareOrder};

mod body;
mod check;
mod route;

/// One thing the owner can ask the market to do.
#[derive(Debug, Clone, PartialEq)]
pub enum Op {
    /// What can be bought. Anonymous.
    Browse,
    /// This appliance's listings, purchases, sales and entitlements.
    Account,
    List {
        kind: String,
        unit_price: u64,
        capacity: u64,
    },
    Close {
        listing_id: String,
    },
    Order {
        listing_id: String,
        quantity: u64,
    },
    /// Set this box's USDC payout address for one family of networks.
    /// `signature` is the wallet's signature of the payout message the edge
    /// checks: `personal_sign` on an EVM chain, ed25519 on Solana.
    Payout {
        address: String,
        signature: String,
        /// `evm` or `solana`; `evm` when absent.
        family: Option<String>,
        /// This box's derived public UUID, which the edge vouches for
        /// domains by. [`Op::with_box_uuid`] fills it in.
        box_uuid: Option<String>,
    },
    /// The watch-only key this box is paid to in a coin other than USDC:
    /// Bitcoin's extended public key or ranged descriptor, Monero's primary
    /// address with its private view key, or Zcash's unified viewing key.
    /// Never a spending key.
    CoinKey {
        coin: String,
        key: String,
        view_key: Option<String>,
        /// As for [`Op::Payout`].
        box_uuid: Option<String>,
    },
    /// An address and amount to pay `order_id` in `coin`, or what reached it.
    CoinPay {
        order_id: String,
        coin: String,
    },
    /// Tell the edge a USDC transaction on `network` paid `order_id`.
    Confirm {
        order_id: String,
        tx: String,
        network: Option<String>,
    },
    /// Set the key of the backup door of storage this box bought
    /// (`backup::Door::key` in state-core). The secret it hashes never leaves.
    StorageDoor {
        order_id: String,
        door: String,
    },
    /// Pay this box the sales whose slots are over, without waiting for the
    /// edge to do it a day later. The edge refuses (409) while none are.
    Release,
    /// Tell the edge a USDC transfer on the EVM `network` paid this seller's
    /// platform fees on coin sales into the edge's treasury.
    FeePay {
        tx: String,
        network: Option<String>,
    },
    /// Tell the edge this box's escrow keys and read the decisions on
    /// escrowed deposits it waits on this box to sign. Never from the
    /// browser: lososd's own signing pass sends it.
    EscrowDecisions {
        evm: String,
        solana: String,
    },
    /// This box's signature over one decision, the body
    /// [`crate::escrow::Keys::sign`] made.
    EscrowSign(Value),
    /// One allowlisted chain call to `network`, or to the name endpoint for
    /// `ens`. `params` is a JSON array. The answer is the JSON-RPC object,
    /// not a market view.
    Rpc {
        method: String,
        params: String,
        network: Option<String>,
    },
    /// This box's custom domains on the edge, and whether it may add one
    /// (`edge/registrar/src/domains.rs`). Not the market, but the same
    /// relay: the edge wants the proxy token, and only an official edge is
    /// asked.
    Domains,
    DomainAdd {
        domain: String,
    },
    DomainRemove {
        domain: String,
    },
    /// Publish this box's wallet at its names in the edge's zone, with the
    /// wallet's `personal_sign` of the binding message the edge checks
    /// (`edge/registrar/src/domains.rs`, `wallet_message`); both `None`
    /// takes it off.
    DomainWallet {
        address: Option<String>,
        signature: Option<String>,
    },
    /// Take this box off the edge's registry (`/deregister`), so the edge
    /// stops routing to it. What a full erase does last, after the domains
    /// and listings are gone (lososd's `erase`).
    Deregister,
    /// What the edge's operator sells (boxes, gateways). Anonymous.
    Hardware,
    /// A hardware order: the cart, where it ships, the paying wallet. The
    /// edge prices it from its own catalogue.
    HardwareOrder(HardwareOrder),
    /// A mined USDC transfer to the treasury that pays a hardware order.
    HardwarePay {
        order_id: String,
        tx: String,
        network: Option<String>,
    },
    /// The machine images the edge offers, the replica's shape and the
    /// split (`edge/registrar/src/vms.rs`). Anonymous.
    VmImages,
    /// What each replica of this box's machines is doing.
    VmStatus,
    /// Rent `quantity` replicas of `image` from a machine listing.
    VmOrder {
        listing_id: String,
        quantity: u64,
        image: String,
        name: String,
        user_data: Option<String>,
    },
    /// Reserve an upload of the owner's own QCOW2; the answer carries the
    /// single-use path the file is then streamed to.
    VmTicket {
        name: String,
        efi: bool,
    },
    /// Forget one of this box's uploaded images.
    VmRemove {
        upload_id: String,
    },
    /// Buy `euros` of USDC on Base at Binance, delivered to `address`, this
    /// box's wallet (`edge/registrar/src/onramp.rs`). The answer carries
    /// Binance's checkout link.
    Onramp {
        address: String,
        euros: String,
    },
    /// Where one of this box's Binance orders is.
    OnrampStatus {
        order_id: String,
    },
    /// The AI models the edge runs on lent memory, priced for buyers paying
    /// on `network`, with this box's meters, escrow balances and lending
    /// (`edge/registrar/src/server/llm.rs`).
    LlmModels {
        network: Option<String>,
    },
    /// Quote a meter for `model`: one tap per lending box, which the wallet
    /// then opens in the escrow. `spend_per_hour` is the most the meter may
    /// bill in an hour, USDC base units.
    TapQuote {
        model: String,
        network: Option<String>,
        spend_per_hour: u64,
    },
    /// `wallet` opened the meter's taps; the edge reads them back from the
    /// chain, where they are kept under that wallet, and opens the meter.
    TapConfirm {
        meter: String,
        wallet: String,
    },
    /// Stop a meter. The edge closes its taps itself; the wallet signs
    /// nothing. `wallet` names the wallet that began opening a quote's taps
    /// and failed partway, so the edge closes the ones it opened.
    TapStop {
        meter: String,
        wallet: Option<String>,
    },
    /// One request to a running model, billed per token on `meter`.
    LlmChat(ChatAsk),
    /// Jobs rented from the mesh.
    Compute(Compute),
}
