//! The two boxes' side of a USDC escrow: their wallets, the escrow keys
//! they register and sign with, the seller's payout address, and the mined
//! `LososEscrow.pay` receipt a buyer's payment leaves on the chain.

use k256::ecdsa::SigningKey;
use losos_registrar::stablecoin::{payout_message, BASE_SEPOLIA};
use serde_json::{json, Value};

use super::chain::{hex, keccak, Chain};
use super::{Edge, GOOD_TOKEN, OTHER_TOKEN};

mod receipt;
pub use receipt::receipt;

/// The two boxes, each with its escrow key's wallet seed.
pub const BOXES: [(&str, &str, u8); 2] = [
    ("seller-box", GOOD_TOKEN, 201),
    ("buyer-box", OTHER_TOKEN, 202),
];

#[must_use]
pub fn auth(id: &str, token: &str) -> Value {
    json!({ "appliance_id": id, "token": token })
}

#[must_use]
pub fn with(mut base: Value, extra: Value) -> Value {
    if let (Some(b), Value::Object(e)) = (base.as_object_mut(), extra) {
        b.extend(e);
    }
    base
}

/// A wallet from a one-byte seed: its key and lowercase address.
///
/// # Panics
/// When the fixture cannot be set up; a test should fail there.
#[must_use]
pub fn wallet(seed: u8) -> (SigningKey, String) {
    let mut secret = [0u8; 32];
    secret[31] = seed;
    let key = SigningKey::from_bytes((&secret).into()).expect("key");
    let point = key.verifying_key().to_sec1_point(false);
    let address = format!("0x{}", hex(&keccak(&point.as_bytes()[1..])[12..]));
    (key, address)
}

#[must_use]
pub fn personal_sign(key: &SigningKey, message: &str) -> String {
    let mut data = format!("\x19Ethereum Signed Message:\n{}", message.len()).into_bytes();
    data.extend_from_slice(message.as_bytes());
    let (signature, recid) = key.sign_prehash_recoverable(&keccak(&data));
    format!(
        "0x{}{:02x}",
        hex(&signature.to_bytes()),
        u8::from(recid) + 27
    )
}

/// The seller sets the wallet of `seed` as its payout address.
///
/// # Panics
/// When the fixture cannot be set up; a test should fail there.
pub async fn set_payout(edge: &Edge, seed: u8) -> String {
    let (key, address) = wallet(seed);
    let signature = personal_sign(&key, &payout_message(BASE_SEPOLIA, &address));
    let (status, body) = edge
        .post(
            "/market/payout",
            with(
                auth("seller-box", GOOD_TOKEN),
                json!({ "address": address, "signature": signature }),
            ),
        )
        .await;
    assert_eq!(status, 204, "{body}");
    address
}

/// Each box registers its escrow key, as lososd does on its first pass,
/// then keeps signing every decision the edge has waiting for it.
///
/// # Panics
/// When the fixture cannot be set up; a test should fail there.
pub async fn start_boxes(edge: &Edge) {
    for (id, token, seed) in BOXES {
        let body = with(auth(id, token), json!({ "evm": wallet(seed).1 }));
        let (status, text) = edge.post("/market/escrow/decisions", body).await;
        assert_eq!(status, 200, "{text}");
    }
    let (client, base) = (edge.client.clone(), edge.base.clone());
    tokio::spawn(async move {
        loop {
            box_pass(&client, &base).await;
            tokio::time::sleep(std::time::Duration::from_millis(30)).await;
        }
    });
}

/// One pass of both boxes: each signs every decision the edge has waiting
/// for it, the way lososd's market loop does. Returns how many it signed.
///
/// # Panics
/// When the fixture cannot be set up; a test should fail there.
pub async fn box_pass(client: &reqwest::Client, base: &str) -> usize {
    let mut signed = 0;
    for (id, token, seed) in BOXES {
        let (key, address) = wallet(seed);
        let path = "/market/escrow/decisions";
        let asked = with(auth(id, token), json!({ "evm": address }));
        let post = client.post(format!("{base}{path}")).json(&asked);
        let Ok(r) = post.send().await else {
            continue;
        };
        let status = r.status().as_u16();
        let Ok(text) = r.text().await else {
            continue;
        };
        super::echo::Echo::hold("POST", path, &asked, (status, &text)).await;
        let Ok(decisions) = serde_json::from_str::<Vec<Value>>(&text) else {
            continue;
        };
        for d in decisions {
            let escrow =
                losos_registrar::stablecoin::address_bytes(d["escrow"].as_str().unwrap()).unwrap();
            let refund: u64 = d["refund"].as_str().unwrap().parse().unwrap();
            let deposit = d["deposit"].as_u64().unwrap();
            let digest = losos_registrar::escrow_boxes::evm_digest(
                d["chainId"].as_u64().unwrap(),
                escrow,
                deposit,
                u128::from(refund),
            );
            let (sig, recid) = key.sign_prehash_recoverable(&digest);
            let signature = format!("0x{}{:02x}", hex(&sig.to_bytes()), u8::from(recid) + 27);
            let body = json!({
                "network": d["network"], "deposit": deposit,
                "refund": refund, "signature": signature,
            });
            let r = client
                .post(format!("{base}/market/escrow/sign"))
                .json(&with(auth(id, token), body))
                .send()
                .await;
            if r.is_ok_and(|r| r.status() == 204) {
                signed += 1;
            }
        }
    }
    signed
}

/// The buyer pays `invoice` into the escrow for `seller` as deposit
/// `deposit`, mined under the head, and reports the transaction.
///
/// # Panics
/// When the fixture cannot be set up; a test should fail there.
pub async fn pay(edge: &Edge, chain: &Chain, invoice: &Value, seller: &str, deposit: u8) {
    let tx = format!("0x{}", hex(&[deposit; 32]));
    chain.set(|c| {
        let block = c.head() - 1;
        c.receipts_mut()
            .insert(tx.clone(), receipt(invoice, seller, block, deposit));
    });
    let body = json!({ "order_id": invoice["order_id"], "tx": tx });
    let (status, text) = edge
        .post(
            "/market/confirm",
            with(auth("buyer-box", OTHER_TOKEN), body),
        )
        .await;
    assert_eq!(status, 204, "{text}");
}
