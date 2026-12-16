//! The two boxes' side of a USDC escrow: their wallets, the escrow keys
//! they register and sign with, the seller's payout address, and the mined
//! `LososEscrow.pay` receipt a buyer's payment leaves on the chain.

use k256::ecdsa::SigningKey;
use losos_registrar::stablecoin::{payout_message, BASE_SEPOLIA};
use serde_json::{json, Value};

use super::chain::{hex, keccak, word_u, Chain, PAY};
use super::{Edge, GOOD_TOKEN, OTHER_TOKEN};

const HELD_TOPIC: &str =
    "Held(uint256,bytes32,address,address,uint256,uint256,uint64,address,address)";
/// The two boxes, each with its escrow key's wallet seed.
pub const BOXES: [(&str, &str, u8); 2] = [
    ("seller-box", GOOD_TOKEN, 201),
    ("buyer-box", OTHER_TOKEN, 202),
];

pub fn auth(id: &str, token: &str) -> Value {
    json!({ "appliance_id": id, "token": token })
}

pub fn with(mut base: Value, extra: Value) -> Value {
    if let (Some(b), Some(e)) = (base.as_object_mut(), extra.as_object()) {
        for (k, v) in e {
            b.insert(k.clone(), v.clone());
        }
    }
    base
}

/// A wallet from a one-byte seed: its key and lowercase address.
pub fn wallet(seed: u8) -> (SigningKey, String) {
    let mut secret = [0u8; 32];
    secret[31] = seed;
    let key = SigningKey::from_bytes((&secret).into()).expect("key");
    let point = key.verifying_key().to_sec1_point(false);
    let address = format!("0x{}", hex(&keccak(&point.as_bytes()[1..])[12..]));
    (key, address)
}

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
pub async fn box_pass(client: &reqwest::Client, base: &str) -> usize {
    let mut signed = 0;
    for (id, token, seed) in BOXES {
        let (key, address) = wallet(seed);
        let Ok(r) = client
            .post(format!("{base}/market/escrow/decisions"))
            .json(&with(auth(id, token), json!({ "evm": address })))
            .send()
            .await
        else {
            continue;
        };
        let Ok(decisions) = r.json::<Vec<Value>>().await else {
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

/// A mined `LososEscrow.pay` holding `invoice` for `seller` as deposit
/// `deposit`, in block `block`.
pub fn receipt(invoice: &Value, seller: &str, block: u64, deposit: u8) -> Value {
    let amount = |key: &str| -> u128 { invoice[key].as_str().unwrap().parse().unwrap() };
    let deadline = u128::from(invoice["deadline"].as_u64().unwrap());
    let boxes = invoice["chains"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["buyer_box"].is_string())
        .expect("an escrowed network");
    let buyer_box = boxes["buyer_box"].as_str().unwrap();
    let seller_box = boxes["seller_box"].as_str().unwrap();
    json!({
        "status": "0x1",
        "blockNumber": format!("0x{block:x}"),
        "logs": [{
            "address": PAY,
            "topics": [
                format!("0x{}", hex(&keccak(HELD_TOPIC.as_bytes()))),
                format!("0x{}", word_u(u128::from(deposit))),
                invoice["order_id_hash"],
                "0x0000000000000000000000003333333333333333333333333333333333333333",
            ],
            "data": format!(
                "0x000000000000000000000000{}{}{}{}000000000000000000000000{}000000000000000000000000{}",
                &seller[2..],
                word_u(amount("gross")),
                word_u(amount("fee")),
                word_u(deadline),
                &buyer_box[2..],
                &seller_box[2..],
            ),
        }],
    })
}

/// The buyer pays `invoice` into the escrow for `seller` as deposit
/// `deposit`, mined under the head, and reports the transaction.
pub async fn pay(edge: &Edge, chain: &Chain, invoice: &Value, seller: &str, deposit: u8) {
    let tx = format!("0x{}", hex(&[deposit; 32]));
    chain.set(|c| {
        let block = c.head - 1;
        c.receipts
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
