//! The receipt a buyer's `LososEscrow.pay` leaves on the chain.

use serde_json::{json, Value};

use super::super::chain::{hex, keccak, word_u, PAY};

fn held_topic() -> &'static str {
    "Held(uint256,bytes32,address,address,uint256,uint256,uint64,address,address)"
}

/// A mined `LososEscrow.pay` holding `invoice` for `seller` as deposit
/// `deposit`, in block `block`.
///
/// # Panics
/// When the fixture cannot be set up; a test should fail there.
#[must_use]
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
                format!("0x{}", hex(&keccak(held_topic().as_bytes()))),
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
