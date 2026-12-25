//! What an address received.

use serde_json::Value;

/// What an address received.
pub(super) struct Received;

impl Received {
    /// How much of `mint` the token accounts `owner` holds gained in the
    /// transaction, from its pre and post token balances. An account the
    /// transaction created has no pre balance, which counts as zero.
    pub(super) fn received(meta: &Value, mint: &str, owner: &str) -> Result<i128, &'static str> {
        let balances = |key: &str| -> Result<Vec<(u64, i128)>, &'static str> {
            let Some(list) = meta[key].as_array() else {
                return Ok(Vec::new());
            };
            list.iter()
                .filter(|b| b["mint"] == mint && b["owner"] == owner)
                .map(|b| {
                    let index = b["accountIndex"]
                        .as_u64()
                        .ok_or("the receipt is malformed")?;
                    let amount = b["uiTokenAmount"]["amount"]
                        .as_str()
                        .and_then(|a| a.parse::<i128>().ok())
                        .ok_or("the receipt is malformed")?;
                    Ok((index, amount))
                })
                .collect()
        };
        let pre = balances("preTokenBalances")?;
        let post = balances("postTokenBalances")?;
        let mut total = 0i128;
        for (index, after) in &post {
            let before = pre
                .iter()
                .find(|(i, _)| i == index)
                .map_or(0, |(_, amount)| *amount);
            total += after - before;
        }
        // An account that was emptied and closed has a pre balance and no post.
        for (index, before) in &pre {
            if !post.iter().any(|(i, _)| i == index) {
                total -= before;
            }
        }
        Ok(total)
    }
}
