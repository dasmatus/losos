//! Bitcoin orders, through the edge's own `bitcoind`.
//!
//! The seller hands the edge a watch-only key: an extended public key or an
//! output descriptor. For each order the edge derives the next receive
//! address from it, imports that one address into a watch-only wallet on its
//! node and reads back what arrived there. The edge never holds a private
//! key, and the coins go straight to the seller's wallet; the buyer never
//! has to report a transaction.
//!
//! The node is reached over JSON-RPC with its cookie, read on every call
//! because `bitcoind` writes a new one each time it starts.

use std::path::Path;
use std::time::Duration;

use serde_json::{json, Value};

use crate::coins::Received;
use crate::market::MarketError;

/// Where the edge's node listens and how it signs in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BtcOpts {
    /// `http://127.0.0.1:8332`, or https. Same rule as a USDC endpoint.
    pub rpc: String,
    /// The node's `.cookie`, `__cookie__:<password>`.
    pub cookie_file: String,
    /// The watch-only wallet the order addresses are imported into. Made on
    /// first use, with private keys disabled.
    pub wallet: String,
}

/// The wallet name when none is given.
pub const DEFAULT_WALLET: &str = "losos-watch";

/// The chains a test edge may watch, and the one a live edge must.
pub(crate) fn chain_fits(chain: &str, test: bool) -> bool {
    if test {
        matches!(chain, "test" | "testnet4" | "signet" | "regtest")
    } else {
        chain == "main"
    }
}

// ── Keys ──────────────────────────────────────────────────────────────────

const XPUB: [u8; 4] = [0x04, 0x88, 0xb2, 0x1e];
const TPUB: [u8; 4] = [0x04, 0x35, 0x87, 0xcf];

/// The extended-key prefixes wallets export, the version `bitcoind` reads in
/// their place, and the script they stand for. An xpub or tpub is read as
/// native `SegWit`, which is what wallets make by default now.
const PREFIXES: [([u8; 4], [u8; 4], &str); 6] = [
    (XPUB, XPUB, "wpkh"),
    (TPUB, TPUB, "wpkh"),
    ([0x04, 0xb2, 0x47, 0x46], XPUB, "wpkh"),    // zpub
    ([0x04, 0x5f, 0x1c, 0xf6], TPUB, "wpkh"),    // vpub
    ([0x04, 0x9d, 0x7c, 0xb2], XPUB, "sh-wpkh"), // ypub
    ([0x04, 0x4a, 0x52, 0x62], TPUB, "sh-wpkh"), // upub
];

/// Descriptor functions a seller may paste whole.
const FUNCTIONS: [&str; 5] = ["wpkh(", "sh(wpkh(", "tr(", "pkh(", "wsh("];

fn sha256d(bytes: &[u8]) -> [u8; 32] {
    let once = ring::digest::digest(&ring::digest::SHA256, bytes);
    let twice = ring::digest::digest(&ring::digest::SHA256, once.as_ref());
    let mut out = [0u8; 32];
    out.copy_from_slice(twice.as_ref());
    out
}

fn base58check_decode(text: &str) -> Option<Vec<u8>> {
    let raw = crate::solana::base58_decode(text)?;
    if raw.len() < 5 {
        return None;
    }
    let (body, check) = raw.split_at(raw.len() - 4);
    (sha256d(body)[..4] == *check).then(|| body.to_vec())
}

fn base58check_encode(body: &[u8]) -> String {
    let mut raw = body.to_vec();
    raw.extend_from_slice(&sha256d(body)[..4]);
    crate::solana::base58_encode(&raw)
}

/// The ranged descriptor for what the seller pasted, before the node checks
/// it: a descriptor as given (without its checksum), or the receive chain of
/// an extended public key. `None` for anything else, a private key included.
pub(crate) fn descriptor_for(key: &str) -> Option<String> {
    let key = key.trim();
    if key.is_empty() || key.len() > 1024 || key.chars().any(char::is_whitespace) {
        return None;
    }
    if names_a_private_key(key) {
        return None;
    }
    if FUNCTIONS.iter().any(|f| key.starts_with(f)) {
        let body = key.split('#').next()?;
        return body.contains("/*").then(|| body.to_string());
    }
    let raw = base58check_decode(key)?;
    // version 4, depth 1, fingerprint 4, child 4, chain code 32, key 33.
    if raw.len() != 78 {
        return None;
    }
    let (_, as_read, script) = PREFIXES.iter().find(|(v, _, _)| raw[..4] == *v)?;
    let mut body = raw;
    body[..4].copy_from_slice(as_read);
    let xpub = base58check_encode(&body);
    Some(match *script {
        "sh-wpkh" => format!("sh(wpkh({xpub}/0/*))"),
        _ => format!("wpkh({xpub}/0/*)"),
    })
}

/// Whether an extended private key (`xprv`, `tprv`, `zprv`, ...) starts the
/// text or follows a `(`, `]` or `,`, where a descriptor puts its keys. Not a
/// bare `contains("prv")`: base58 public keys hold those three letters often
/// enough (about one seller in two thousand) to refuse a good key.
fn names_a_private_key(key: &str) -> bool {
    std::iter::once(key)
        .chain(key.split(['(', ']', ',']).skip(1))
        .any(|token| token.get(1..4) == Some("prv"))
}

// ── The node ──────────────────────────────────────────────────────────────

/// A JSON-RPC error from the node, with its code.
#[derive(Debug)]
struct RpcError {
    code: i64,
    message: String,
}

pub struct Node<'a> {
    opts: &'a BtcOpts,
}

/// Money is counted in satoshis; the node answers in whole BTC with eight
/// decimals, well inside an f64's exact range for any real amount.
fn sats(value: &Value) -> Option<u128> {
    let btc = value.as_f64()?;
    if !(0.0..=21e6).contains(&btc) {
        return None;
    }
    format!("{:.0}", (btc * 1e8).round().abs()).parse().ok()
}

impl<'a> Node<'a> {
    pub(crate) fn new(opts: &'a BtcOpts) -> Self {
        Node { opts }
    }

    async fn cookie(&self) -> Result<(String, String), MarketError> {
        let raw = tokio::fs::read_to_string(Path::new(&self.opts.cookie_file))
            .await
            .map_err(|_| MarketError::Unconfigured)?;
        let (user, pass) = raw
            .trim()
            .split_once(':')
            .ok_or(MarketError::Unconfigured)?;
        Ok((user.to_string(), pass.to_string()))
    }

    async fn call_at(
        &self,
        wallet: bool,
        method: &str,
        params: Value,
    ) -> Result<Result<Value, RpcError>, MarketError> {
        if !crate::stablecoin::rpc_url_ok(&self.opts.rpc) {
            return Err(MarketError::Unconfigured);
        }
        let (user, pass) = self.cookie().await?;
        let base = self.opts.rpc.trim_end_matches('/');
        let url = if wallet {
            format!("{base}/wallet/{}", self.opts.wallet)
        } else {
            base.to_string()
        };
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(5))
            .build()
            .map_err(|_| MarketError::Unconfigured)?;
        let reply = client
            .post(url)
            .basic_auth(user, Some(pass))
            .json(&json!({"jsonrpc": "1.0", "id": "losos", "method": method, "params": params}))
            .send()
            .await
            .map_err(|_| MarketError::Conflict("the edge's Bitcoin node is not answering"))?;
        // bitcoind answers an RPC error with a 4xx or 5xx and the error in
        // the body, so the body is read whatever the status.
        let body: Value = reply
            .json()
            .await
            .map_err(|_| MarketError::Conflict("the edge's Bitcoin node is not answering"))?;
        if let Some(err) = body.get("error").filter(|e| !e.is_null()) {
            return Ok(Err(RpcError {
                code: err.get("code").and_then(Value::as_i64).unwrap_or(0),
                message: err
                    .get("message")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
            }));
        }
        Ok(Ok(body.get("result").cloned().unwrap_or(Value::Null)))
    }

    async fn call(&self, method: &str, params: Value) -> Result<Value, MarketError> {
        self.call_at(false, method, params).await?.map_err(|e| {
            tracing::warn!("bitcoind {method}: {} ({})", e.message, e.code);
            MarketError::Conflict("the edge's Bitcoin node refused the request")
        })
    }

    async fn wallet_call(&self, method: &str, params: Value) -> Result<Value, MarketError> {
        match self.call_at(true, method, params.clone()).await? {
            Ok(v) => Ok(v),
            // -18: the wallet is not loaded (after a restart) or not made yet.
            Err(e) if e.code == -18 => {
                self.ensure_wallet().await?;
                self.call_at(true, method, params).await?.map_err(|e| {
                    tracing::warn!("bitcoind {method}: {} ({})", e.message, e.code);
                    MarketError::Conflict("the edge's Bitcoin node refused the request")
                })
            }
            Err(e) => {
                tracing::warn!("bitcoind {method}: {} ({})", e.message, e.code);
                Err(MarketError::Conflict(
                    "the edge's Bitcoin node refused the request",
                ))
            }
        }
    }

    /// Load the watch wallet, or make it: blank, descriptor-based, with
    /// private keys disabled, loaded again whenever the node starts.
    async fn ensure_wallet(&self) -> Result<(), MarketError> {
        let name = json!(self.opts.wallet);
        match self.call_at(false, "loadwallet", json!([name])).await? {
            Ok(_) => return Ok(()),
            // -35: already loaded.
            Err(e) if e.code == -35 => return Ok(()),
            Err(_) => {}
        }
        self.call(
            "createwallet",
            json!([name, true, true, "", false, true, true]),
        )
        .await
        .map(|_| ())
    }

    /// Which chain the node follows: `main`, `test`, `testnet4`, `signet` or
    /// `regtest`.
    pub(crate) async fn chain(&self) -> Result<String, MarketError> {
        let info = self.call("getblockchaininfo", json!([])).await?;
        info.get("chain")
            .and_then(Value::as_str)
            .map(str::to_string)
            .ok_or(MarketError::Conflict(
                "the edge's Bitcoin node gave no chain",
            ))
    }

    /// The node's checked form of a seller's key: the descriptor with its
    /// checksum. Refused when it is not ranged, carries a private key, or
    /// names another network's keys (the node will not parse those).
    pub(crate) async fn check_key(&self, key: &str) -> Result<String, MarketError> {
        let desc = descriptor_for(key).ok_or(MarketError::Invalid(
            "that is not an extended public key or a ranged descriptor",
        ))?;
        let Ok(info) = self
            .call_at(false, "getdescriptorinfo", json!([desc]))
            .await?
        else {
            return Err(MarketError::Invalid(
                "that key is not for the network this edge uses",
            ));
        };
        if info.get("hasprivatekeys").and_then(Value::as_bool) != Some(false) {
            return Err(MarketError::Invalid(
                "send the public key, never a private one",
            ));
        }
        if info.get("isrange").and_then(Value::as_bool) != Some(true) {
            return Err(MarketError::Invalid(
                "the descriptor must be ranged, ending in /*",
            ));
        }
        info.get("descriptor")
            .and_then(Value::as_str)
            .map(str::to_string)
            .ok_or(MarketError::Conflict(
                "the edge's Bitcoin node gave no descriptor",
            ))
    }

    /// The address at `index` of a checked descriptor.
    pub(crate) async fn derive(&self, descriptor: &str, index: u32) -> Result<String, MarketError> {
        let found = self
            .call("deriveaddresses", json!([descriptor, [index, index]]))
            .await?;
        found
            .get(0)
            .and_then(Value::as_str)
            .map(str::to_string)
            .ok_or(MarketError::Conflict(
                "the edge's Bitcoin node derived no address",
            ))
    }

    /// Watch `address` from now on, labelled with the order.
    pub(crate) async fn watch(&self, address: &str, label: &str) -> Result<(), MarketError> {
        let info = self
            .call("getdescriptorinfo", json!([format!("addr({address})")]))
            .await?;
        let desc = info
            .get("descriptor")
            .and_then(Value::as_str)
            .ok_or(MarketError::Conflict(
                "the edge's Bitcoin node gave no descriptor",
            ))?;
        let reply = self
            .wallet_call(
                "importdescriptors",
                json!([[{"desc": desc, "timestamp": "now", "label": label}]]),
            )
            .await?;
        let ok = reply
            .get(0)
            .and_then(|r| r.get("success"))
            .and_then(Value::as_bool)
            == Some(true);
        if ok {
            Ok(())
        } else {
            Err(MarketError::Conflict(
                "the edge's Bitcoin node would not watch the address",
            ))
        }
    }

    /// Every payment `address` received, mempool included. A transaction the
    /// chain dropped for a conflicting one is left out.
    pub(crate) async fn received(&self, address: &str) -> Result<Vec<Received>, MarketError> {
        let rows = self
            .wallet_call("listreceivedbyaddress", json!([0, true, true, address]))
            .await?;
        let mut txids: Vec<String> = rows
            .as_array()
            .into_iter()
            .flatten()
            .filter(|r| r.get("address").and_then(Value::as_str) == Some(address))
            .flat_map(|r| {
                r.get("txids")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default()
            })
            .filter_map(|t| t.as_str().map(str::to_string))
            .collect();
        txids.sort();
        txids.dedup();
        let mut out = Vec::new();
        for txid in txids {
            let tx = self
                .wallet_call("gettransaction", json!([txid, true]))
                .await?;
            let confirmations = tx.get("confirmations").and_then(Value::as_i64).unwrap_or(0);
            if confirmations < 0 {
                continue;
            }
            let amount: u128 = tx
                .get("details")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter(|d| d.get("address").and_then(Value::as_str) == Some(address))
                .filter(|d| d.get("category").and_then(Value::as_str) == Some("receive"))
                .filter_map(|d| d.get("amount").and_then(sats))
                .sum();
            if amount == 0 {
                continue;
            }
            out.push(Received {
                tx: txid,
                amount,
                confirmations: confirmations.unsigned_abs(),
                first_seen: tx.get("timereceived").and_then(Value::as_u64).unwrap_or(0),
            });
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests;
