//! This box's escrow keys, and which of the edge's decisions it signs. A
//! USDC payment held in escrow moves only when two of three keys agree: the
//! edge's, the buyer's box's and the seller's box's
//! (`edge/contracts/src/LososEscrow.sol`, `edge/contracts/solana`).

// Both of a box's keys come from one secret, the `market-escrow-key`
// credential: a secp256k1 key for EVM networks and an ed25519 key for
// Solana, each derived from it by SHA-256 with a label of its own, so the
// secret itself never signs anything.
//
// The edge decides; the box agrees only to what pays its own owner. The
// seller's box signs a release (nothing back to the buyer) of one of its
// own sales. The buyer's box signs a refund or a split of one of its own
// purchases, or the full refund of a payment no order took. Everything
// else is refused here, whatever the edge asks, so a stolen edge key and a
// box's signature never add up to a move against that box's owner.

mod decision;
mod invoice;
mod keys;
mod mine;
mod sign;
mod text;

pub use keys::Keys;
pub use mine::Mine;

use decision::{Decision, EvmDecision};
pub(crate) use text::{Base58, Hex};

#[cfg(test)]
mod tests;
