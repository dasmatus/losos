use std::sync::Mutex as StdMutex;
use std::time::Duration;

use super::*;
use crate::inference::{HeadFuture, HeadSpec, Heads, InferenceOpts};
use crate::market::Mode;
use crate::market::{MarketOpts, Seller, DEFAULT_COIN_FEE_LIMIT};
use crate::stablecoin::testing::sepolia_opts as usdc;

mod billing;
mod ending;
mod escrow;
mod heads;
mod limits;
mod quotes;
mod world;

use escrow::{key, treasury, MemoryEscrow};
use heads::FakeHeads;
use world::world;

fn buyer() -> &'static str {
    "buyer-box"
}

fn wallet() -> &'static str {
    "0x00000000000000000000000000000000000000b1"
}

fn thief() -> &'static str {
    "0x00000000000000000000000000000000000000ee"
}

fn hour() -> u64 {
    3600
}

/// Base units per million tokens: a token in costs one base unit and a
/// token out two, so the sums below stay readable.
fn price_in() -> u64 {
    1_000_000
}

fn price_out() -> u64 {
    2_000_000
}

fn seller_address(n: u8) -> String {
    format!("0x{:040x}", 0xa0 + u32::from(n))
}
