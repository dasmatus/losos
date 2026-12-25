use super::*;

// anvil's first default key. Never holds anything real.
fn key() -> &'static str {
    "ac0974bec39a17e36ba4a6b4d238ff944bacb478cbed5efcae784d7bf4f2ff80"
}

/// A held deposit on a local chain, released by the edge's own signer:
/// `edge/contracts/test-payment.ts` writes the file and runs this. A node
/// that takes the transaction and an escrow that then reads `Released`
/// is the proof the encoding and the signature are right.
#[tokio::test]
async fn an_anvil_deposit_is_released_by_the_edge_key() {
    let Ok(path) = std::env::var("LOSOS_ANVIL_ESCROW") else {
        return;
    };
    let meta: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&path).expect("escrow file")).unwrap();
    let rpc = meta["rpc"].as_str().unwrap();
    let escrow = meta["escrow"].as_str().unwrap();
    let deposit = meta["deposit"].as_u64().unwrap();
    let releaser = Releaser::from_hex(meta["releaser_key"].as_str().unwrap()).unwrap();
    assert_eq!(
        stablecoin::deposit_state(rpc, escrow, deposit)
            .await
            .unwrap(),
        stablecoin::DepositState::Held
    );
    let to = stablecoin::address_bytes(escrow).unwrap();
    // The edge's key alone is one of the three: refused at the estimate,
    // so nothing is sent.
    assert!(
        send(rpc, 31337, &releaser, to, release_data(deposit, &[]), false)
            .await
            .is_err()
    );
    // The seller's box agrees to the release; with the edge that is two.
    let seller_box = k256::ecdsa::SigningKey::from_slice(
        &stablecoin::decode_hex(meta["seller_box_key"].as_str().unwrap()).unwrap(),
    )
    .unwrap();
    let digest = crate::escrow_boxes::evm_digest(31337, to, deposit, 0);
    let (sig, recid) = seller_box.sign_prehash_recoverable(&digest);
    let mut sig = sig.to_bytes().to_vec();
    sig.push(27 + u8::from(recid));
    let sigs = [sig];
    let hash = send(
        rpc,
        31337,
        &releaser,
        to,
        release_data(deposit, &sigs),
        false,
    )
    .await
    .unwrap();
    // anvil answers eth_sendRawTransaction before it has mined the
    // block, so the receipt can be a moment behind, as on a real chain.
    let mut receipt = stablecoin::fetch_receipt(rpc, &hash).await;
    for _ in 0..50 {
        if receipt.is_ok() {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        receipt = stablecoin::fetch_receipt(rpc, &hash).await;
    }
    let receipt = receipt.unwrap();
    assert_eq!(receipt["status"], "0x1", "{receipt}");
    assert_eq!(
        stablecoin::deposit_state(rpc, escrow, deposit)
            .await
            .unwrap(),
        stablecoin::DepositState::Released
    );
    // Released once: the escrow refuses a second call at the estimate,
    // so nothing is sent.
    assert!(send(
        rpc,
        31337,
        &releaser,
        to,
        release_data(deposit, &sigs),
        false
    )
    .await
    .is_err());
}

async fn mined(rpc: &str, hash: &str) -> serde_json::Value {
    // anvil answers eth_sendRawTransaction before it has mined the
    // block, so the receipt can be a moment behind, as on a real chain.
    let mut receipt = stablecoin::fetch_receipt(rpc, hash).await;
    for _ in 0..50 {
        if receipt.is_ok() {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        receipt = stablecoin::fetch_receipt(rpc, hash).await;
    }
    receipt.unwrap()
}

/// `LOSOS_ANVIL_TAPS`, written by `edge/contracts/test-payment.ts`: a
/// wallet topped up and opened one tap; the edge key settles it within
/// the head start, is refused past the cap, and closes it.
#[tokio::test]
async fn an_anvil_tap_is_settled_within_its_cap_and_closed() {
    let Ok(path) = std::env::var("LOSOS_ANVIL_TAPS") else {
        return;
    };
    let meta: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&path).expect("taps file")).unwrap();
    let rpc = meta["rpc"].as_str().unwrap();
    let escrow = meta["escrow"].as_str().unwrap();
    let rate = meta["rate"].as_u64().unwrap();
    let releaser = Releaser::from_hex(meta["releaser_key"].as_str().unwrap()).unwrap();
    let buyer = stablecoin::address_bytes(meta["buyer"].as_str().unwrap()).unwrap();
    // The escrow's own `tapKey`, read back by the script, is what the
    // edge works out.
    let tap = stablecoin::tap_key(buyer, meta["tap"].as_str().unwrap());
    assert_eq!(
        format!("0x{}", crate::identity::to_hex(&tap)),
        meta["tap_key"].as_str().unwrap()
    );
    let seller = stablecoin::address_bytes(meta["seller"].as_str().unwrap()).unwrap();
    let word = |a: [u8; 20]| {
        let mut w = [0u8; 32];
        w[12..].copy_from_slice(&a);
        w
    };
    let to = stablecoin::address_bytes(escrow).unwrap();

    let open = stablecoin::tap_state(rpc, escrow, tap)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(open.buyer(), word(buyer));
    assert_eq!(open.seller(), word(seller));
    assert_eq!(open.rate(), rate);
    assert_eq!(open.fee_bps(), 400);
    assert_eq!(open.closed_at(), None);
    let before = stablecoin::wallet_view(rpc, escrow, buyer).await.unwrap();
    assert_eq!(before.balance(), meta["topped_up"].as_u64().unwrap());

    // The head start: an hour at the rate is billable the moment the
    // tap opens.
    let hash = send(rpc, 31337, &releaser, to, settle_tap_data(tap, rate), false)
        .await
        .unwrap();
    assert_eq!(mined(rpc, &hash).await["status"], "0x1");
    let settled = stablecoin::tap_state(rpc, escrow, tap)
        .await
        .unwrap()
        .unwrap();
    assert!(settled.settled_at() > open.settled_at());
    let after = stablecoin::wallet_view(rpc, escrow, buyer).await.unwrap();
    assert_eq!(after.balance(), before.balance() - rate);

    // The cap moved with it: another hour's worth a moment later is
    // refused at the estimate, so nothing is sent.
    assert!(
        send(rpc, 31337, &releaser, to, settle_tap_data(tap, rate), false)
            .await
            .is_err()
    );
    // So is a settle of nothing.
    assert!(
        send(rpc, 31337, &releaser, to, settle_tap_data(tap, 0), false)
            .await
            .is_err()
    );

    let hash = send(rpc, 31337, &releaser, to, close_tap_data(tap), false)
        .await
        .unwrap();
    assert_eq!(mined(rpc, &hash).await["status"], "0x1");
    let closed = stablecoin::tap_state(rpc, escrow, tap)
        .await
        .unwrap()
        .unwrap();
    assert!(closed.closed_at().is_some());
    // Closed once.
    assert!(send(rpc, 31337, &releaser, to, close_tap_data(tap), false)
        .await
        .is_err());
}

mod encoding;
