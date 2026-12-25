//! A stand-in for an EVM chain and a Solana cluster: one JSON-RPC endpoint
//! on loopback that answers the calls the registrar makes for USDC. Every
//! market edge in these tests points its Base Sepolia network here.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use axum::extract::State;
use axum::response::IntoResponse;
use axum::{Json, Router};
use losos_registrar::stablecoin::{BASE_SEPOLIA, USDC_BASE_SEPOLIA};
use serde_json::{json, Value};
use sha3::{Digest, Keccak256};

/// The escrow contract, `LososEscrow`, the edge is configured with.
pub const PAY: &str = "0x1111111111111111111111111111111111111111";
pub const TREASURY: &str = "0x4444444444444444444444444444444444444444";
/// Anvil's first key, as the edge's releaser.
pub const RELEASER_KEY: &str = "0xac0974bec39a17e36ba4a6b4d238ff944bacb478cbed5efcae784d7bf4f2ff80";
pub const RELEASER: &str = "0xf39fd6e51aad88f6f4ce6ab8827279cfffb92266";
/// A local validator's genesis, which the test Solana network names.
pub const LOCAL_GENESIS: &str = "DhAHV5FNDCT3mnxKYD4jGR9Luk9eA9TTjxHG557JT2Bm";

#[derive(Clone, losos_fields::Fields)]
#[fields(get)]
pub struct Chain {
    inner: Arc<Mutex<ChainState>>,
}

#[derive(losos_fields::Fields)]
#[fields(
    get(head, sent),
    set(chain_id, usdc, treasury, head, releaser, genesis),
    edit(receipts, code, deposits, calls, transactions)
)]
pub struct ChainState {
    chain_id: u64,
    usdc: String,
    treasury: String,
    head: u64,
    receipts: HashMap<String, Value>,
    releaser: String,
    /// `eth_getCode` by lowercase address; an account without code if absent.
    code: HashMap<String, String>,
    /// Deposit states the escrow reports; held if absent.
    deposits: HashMap<u64, u8>,
    /// What any other `eth_call` answers, by its call data.
    calls: HashMap<String, Value>,
    /// Raw transactions the edge sent, in order.
    sent: Vec<String>,
    /// Solana: what `getGenesisHash` answers, and `getTransaction` results.
    genesis: String,
    transactions: HashMap<String, Value>,
}

impl Chain {
    /// # Panics
    /// When the fixture cannot be set up; a test should fail there.
    pub fn set(&self, f: impl FnOnce(&mut ChainState)) {
        f(&mut self.inner.lock().expect("chain not poisoned"));
    }
}

#[must_use]
pub fn keccak(data: &[u8]) -> [u8; 32] {
    Keccak256::digest(data).into()
}

#[must_use]
pub fn hex(bytes: &[u8]) -> String {
    losos_registrar::identity::to_hex(bytes)
}

#[must_use]
pub fn word_u(n: u128) -> String {
    format!("{n:064x}")
}

fn word(address: &str) -> String {
    format!("0x000000000000000000000000{}", &address[2..])
}

fn call(st: &ChainState, data: &str) -> Value {
    match data {
        "0x3e413bee" => json!(word(&st.usdc)),
        "0x61d027b3" => json!(word(&st.treasury)),
        "0x02691bcb" => json!(word(&st.releaser)),
        data if data.starts_with("0xb02c43d0") => {
            let id = u64::from_str_radix(&data[data.len() - 16..], 16).unwrap();
            let state = st.deposits.get(&id).copied().unwrap_or(1);
            json!(format!(
                "0x{}{}",
                "0".repeat(64 * 6),
                word_u(u128::from(state))
            ))
        }
        _ => st.calls.get(data).cloned().unwrap_or(Value::Null),
    }
}

async fn rpc(State(chain): State<Chain>, Json(req): Json<Value>) -> impl IntoResponse {
    let param = |i: usize| req["params"][i].as_str().unwrap_or("").to_string();
    if req["method"] == "eth_sendRawTransaction" {
        let raw = param(0);
        let bytes: Vec<u8> = (2..raw.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&raw[i..i + 2], 16).unwrap())
            .collect();
        chain.set(|c| c.sent.push(raw));
        let hash = format!("0x{}", hex(&keccak(&bytes)));
        return Json(json!({ "jsonrpc": "2.0", "id": req["id"], "result": hash }));
    }
    let st = chain.inner.lock().expect("chain not poisoned");
    let result = match req["method"].as_str().unwrap_or("") {
        "eth_chainId" => json!(format!("0x{:x}", st.chain_id)),
        "eth_blockNumber" => json!(format!("0x{:x}", st.head)),
        "eth_call" => call(&st, req["params"][0]["data"].as_str().unwrap_or("")),
        "eth_getCode" => json!(st
            .code
            .get(&param(0))
            .cloned()
            .unwrap_or_else(|| "0x".to_string())),
        "eth_getTransactionCount" => json!(format!("0x{:x}", st.sent.len())),
        "eth_estimateGas" => json!("0x15f90"),
        "eth_getBlockByNumber" => json!({ "baseFeePerGas": "0x3b9aca00" }),
        "eth_maxPriorityFeePerGas" => json!("0xf4240"),
        "eth_getTransactionReceipt" => st.receipts.get(&param(0)).cloned().unwrap_or(Value::Null),
        "getGenesisHash" => json!(st.genesis),
        "getTransaction" => {
            // The edge must ask for what is confirmed, parsed.
            assert_eq!(req["params"][1]["commitment"], "confirmed");
            assert_eq!(req["params"][1]["encoding"], "jsonParsed");
            st.transactions
                .get(&param(0))
                .cloned()
                .unwrap_or(Value::Null)
        }
        _ => Value::Null,
    };
    Json(json!({ "jsonrpc": "2.0", "id": req["id"], "result": result }))
}

/// Start the chain on an ephemeral port: the handle and its URL.
///
/// # Panics
/// When the fixture cannot be set up; a test should fail there.
pub async fn start_chain() -> (Chain, String) {
    let chain = Chain {
        inner: Arc::new(Mutex::new(ChainState {
            chain_id: BASE_SEPOLIA,
            usdc: USDC_BASE_SEPOLIA.to_string(),
            treasury: TREASURY.to_string(),
            head: 100,
            receipts: HashMap::new(),
            releaser: RELEASER.to_string(),
            code: HashMap::new(),
            deposits: HashMap::new(),
            calls: HashMap::new(),
            sent: Vec::new(),
            genesis: LOCAL_GENESIS.to_string(),
            transactions: HashMap::new(),
        })),
    };
    let app = Router::new()
        .route("/", axum::routing::post(rpc))
        .with_state(chain.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the chain stub");
    let port = listener.local_addr().expect("local_addr").port();
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (chain, format!("http://127.0.0.1:{port}/"))
}
