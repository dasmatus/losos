//! What went over the wire, and what was booked.

use super::{REFUND, RELEASE, SETTLE};
use crate::common::chain::Chain;
use crate::common::Edge;
use serde_json::Value;

/// The escrow calls the edge has sent, as `(selector, deposit)`.
pub(super) fn sent_calls(chain: &Chain) -> Vec<(String, u64)> {
    let raws = chain
        .inner()
        .lock()
        .expect("chain not poisoned")
        .sent()
        .clone();
    raws.iter()
        .map(|raw| {
            // The call data sits between the address and the signature;
            // nothing before it spells either selector.
            let at = raw
                .find(RELEASE)
                .or_else(|| raw.find(REFUND))
                .or_else(|| raw.find(SETTLE))
                .expect("an escrow call");
            let deposit = u64::from_str_radix(&raw[at + 8 + 48..at + 8 + 64], 16).unwrap();
            (raw[at..at + 8].to_string(), deposit)
        })
        .collect()
}

/// The edge's test-mode ledger as it stands on disk.
pub(super) fn ledger(edge: &Edge) -> Value {
    let raw = std::fs::read(edge.dir().join("market-test.json")).expect("read the ledger");
    serde_json::from_slice(&raw).expect("the ledger is JSON")
}
