//! USDC on Solana, the second family [`crate::stablecoin`] settles on.
//!
//! There is no pay contract. The buyer's wallet sends one transaction with
//! two `TransferChecked` instructions, the seller's share and the fee, and a
//! memo naming the order. The edge reads that transaction back at the
//! `confirmed` commitment and checks the token balances it moved, which is
//! what a Solana explorer shows too. A transaction cannot carry two memos
//! for one order and a ledger keeps every signature it counted, so one
//! payment cannot pay twice.

use ring::signature::{UnparsedPublicKey, ED25519};
use serde_json::{json, Value};

use crate::market::MarketError;
use crate::stablecoin::{call_result, Relay};

/// Methods the registrar forwards for a Solana wallet. `sendTransaction` is
/// the only one that publishes anything, and only a transaction the wallet
/// has already signed.
pub const METHODS: &[&str] = &[
    "getAccountInfo",
    "getBalance",
    "getBlockHeight",
    "getFeeForMessage",
    "getGenesisHash",
    "getLatestBlockhash",
    "getMinimumBalanceForRentExemption",
    "getSignatureStatuses",
    "getSlot",
    "getTokenAccountBalance",
    "getTokenAccountsByOwner",
    "getTransaction",
    "isBlockhashValid",
    "sendTransaction",
    "simulateTransaction",
];

/// A Solana transaction is at most 1232 bytes; base64 of that is 1644.
const MAX_WIRE_TX: usize = 1644;

/// What one paid order must look like on Solana.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExpectedTransfer {
    /// Circle's USDC mint for the network.
    pub mint: String,
    /// The seller's payout owner (base58); the tokens land in its account.
    pub seller: String,
    pub treasury: String,
    /// Base units the seller receives: gross less the fee.
    pub seller_amount: u128,
    pub fee: u128,
    /// The memo the wallet writes: the order id hash, `0x` + 64 hex.
    pub memo: String,
}

/// A base58 public key, re-encoded, or `None` unless it is 32 bytes.
#[must_use]
pub fn normalize_address(raw: &str) -> Option<String> {
    let bytes = base58_decode(raw.trim())?;
    (bytes.len() == 32).then(|| base58_encode(&bytes))
}

/// A base58 transaction signature (64 bytes), re-encoded.
#[must_use]
pub fn normalize_signature(raw: &str) -> Option<String> {
    let bytes = base58_decode(raw.trim())?;
    (bytes.len() == 64).then(|| base58_encode(&bytes))
}

/// Whether `signature` (base58, 64 bytes) is `address`'s ed25519 signature
/// of `message`. Wallets sign the UTF-8 bytes as they are, with no prefix.
#[must_use]
pub fn verify_message(message: &[u8], address: &str, signature: &str) -> bool {
    let (Some(key), Some(sig)) = (base58_decode(address), base58_decode(signature)) else {
        return false;
    };
    key.len() == 32
        && sig.len() == 64
        && UnparsedPublicKey::new(&ED25519, &key)
            .verify(message, &sig)
            .is_ok()
}

/// A `sendTransaction` call: one base64 string of a signed transaction, and
/// at most an options object.
pub(crate) fn wire_tx_ok(params: &Value) -> bool {
    let Some(p) = params.as_array() else {
        return false;
    };
    let Some(wire) = p.first().and_then(Value::as_str) else {
        return false;
    };
    p.len() <= 2
        && p.get(1).is_none_or(Value::is_object)
        && (100..=MAX_WIRE_TX).contains(&wire.len())
        && wire
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'/' | b'='))
}

/// Check that the sealed endpoint is the cluster this edge settles on. The
/// genesis hash is what tells devnet from mainnet, the way a chain id does
/// on an EVM chain.
pub(crate) async fn check_genesis(rpc_url: &str, want: &str) -> Result<(), MarketError> {
    let got = call_result(rpc_url, Relay::Solana, "getGenesisHash", json!([])).await?;
    if got.as_str() != Some(want) {
        return Err(MarketError::Conflict(
            "the chain endpoint is on a different cluster",
        ));
    }
    Ok(())
}

/// The transaction at the `confirmed` commitment, or a conflict while it is
/// not there yet.
pub(crate) async fn fetch_transaction(
    rpc_url: &str,
    signature: &str,
) -> Result<Value, MarketError> {
    let reply = crate::stablecoin::forward_rpc(
        rpc_url,
        Relay::Solana,
        "getTransaction",
        &json!([
            signature,
            {
                "encoding": "jsonParsed",
                "commitment": "confirmed",
                "maxSupportedTransactionVersion": 0
            }
        ]),
        &json!(1),
    )
    .await?;
    match reply.get("result") {
        Some(Value::Object(_)) => Ok(reply["result"].clone()),
        Some(Value::Null) | None => {
            Err(MarketError::Conflict("the transaction is not on chain yet"))
        }
        _ => Err(MarketError::Conflict(
            "the chain endpoint did not answer JSON",
        )),
    }
}

/// Whether `tx` (a `getTransaction` result, `jsonParsed`) succeeded, names
/// the order in a memo and moved exactly the order's USDC to the seller and
/// the treasury. A static sentence on failure, safe to show the owner.
pub(crate) fn transfer_matches(
    tx: &Value,
    expected: &ExpectedTransfer,
) -> Result<(), &'static str> {
    let meta = tx
        .get("meta")
        .filter(|m| m.is_object())
        .ok_or("the transaction has no result")?;
    if !meta["err"].is_null() {
        return Err("the transaction failed");
    }
    let instructions = tx["transaction"]["message"]["instructions"]
        .as_array()
        .ok_or("the transaction has no instructions")?;
    let names_order = instructions.iter().any(|i| {
        (i["program"] == "spl-memo" || i["programId"] == MEMO_PROGRAM)
            && i["parsed"].as_str() == Some(expected.memo.as_str())
    });
    if !names_order {
        return Err("the transaction does not pay this order");
    }
    let seller = received(meta, &expected.mint, &expected.seller)?;
    let treasury = received(meta, &expected.mint, &expected.treasury)?;
    if u128::try_from(seller).ok() != Some(expected.seller_amount)
        || u128::try_from(treasury).ok() != Some(expected.fee)
    {
        return Err("the payment amount is not the order's");
    }
    Ok(())
}

/// The memo program the wallet writes the order into.
pub const MEMO_PROGRAM: &str = "MemoSq4gqABAXKb96qnH8TysNcWxMyWCqXgDLGmfcHr";

/// How much of `mint` the token accounts `owner` holds gained in the
/// transaction, from its pre and post token balances. An account the
/// transaction created has no pre balance, which counts as zero.
fn received(meta: &Value, mint: &str, owner: &str) -> Result<i128, &'static str> {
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

pub(crate) const ALPHABET: &[u8; 58] =
    b"123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";

#[must_use]
pub fn base58_encode(bytes: &[u8]) -> String {
    let zeros = bytes.iter().take_while(|b| **b == 0).count();
    let mut digits: Vec<u8> = Vec::with_capacity(bytes.len() * 138 / 100 + 1);
    for &byte in &bytes[zeros..] {
        let mut carry = u32::from(byte);
        for d in &mut digits {
            carry += u32::from(*d) << 8;
            *d = (carry % 58) as u8;
            carry /= 58;
        }
        while carry > 0 {
            digits.push((carry % 58) as u8);
            carry /= 58;
        }
    }
    let mut out = String::with_capacity(zeros + digits.len());
    out.extend(std::iter::repeat_n('1', zeros));
    out.extend(digits.iter().rev().map(|d| ALPHABET[*d as usize] as char));
    out
}

/// Base58 to bytes. Long enough for a whole transaction's worth of
/// instruction data (1232 bytes), which a `pay` naming both boxes' keys
/// needs; the work grows with the square of the length, so no more.
#[must_use]
pub fn base58_decode(raw: &str) -> Option<Vec<u8>> {
    if raw.is_empty() || raw.len() > 1700 {
        return None;
    }
    let zeros = raw.bytes().take_while(|b| *b == b'1').count();
    let mut bytes: Vec<u8> = Vec::with_capacity(raw.len());
    for c in raw.bytes().skip(zeros) {
        let mut carry = u32::try_from(ALPHABET.iter().position(|a| *a == c)?).ok()?;
        for b in &mut bytes {
            carry += u32::from(*b) * 58;
            *b = (carry & 0xff) as u8;
            carry >>= 8;
        }
        while carry > 0 {
            bytes.push((carry & 0xff) as u8);
            carry >>= 8;
        }
    }
    let mut out = vec![0u8; zeros];
    out.extend(bytes.iter().rev());
    Some(out)
}

#[cfg(test)]
mod tests;
