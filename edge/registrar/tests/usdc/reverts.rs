//! A release the chain turned down.

use super::common::chain::start_chain;
use super::common::escrow::receipt;
use super::common::escrow::set_payout;
use super::{
    confirm, later, mesh, mine_sent, order, start, tx, wait_sent, wait_step, wait_volume, DAY,
    RELEASE,
};

#[tokio::test]
async fn a_release_that_reverts_is_sent_again_while_the_deposit_is_held() {
    let (chain, url) = start_chain().await;
    let edge = start("usdc-release-again", &url, None).await;
    let seller = set_payout(&edge, 7).await;
    let invoice = order(&edge, 10).await;
    let order_id = invoice["order_id"].as_str().unwrap().to_string();
    chain.set(|c| {
        c.set_head(200);
        c.receipts_mut()
            .insert(tx(1), receipt(&invoice, &seller, 100, 1));
    });
    assert_eq!(confirm(&edge, &order_id, &tx(1)).await.0, 204);
    wait_volume(&edge, &order_id).await;
    let edge = later(
        edge,
        "usdc-release-again-later",
        &url,
        31 * DAY + 60,
        mesh(true).await,
    )
    .await;
    wait_sent(&chain, 1).await;
    mine_sent(&chain, "0x0");
    let calls = wait_sent(&chain, 2).await;
    assert!(
        calls.iter().all(|c| *c == (RELEASE.to_string(), 1)),
        "{calls:?}"
    );
    // Someone mined it after all: the escrow says released, so that is that.
    chain.set(|c| {
        c.deposits_mut().insert(1, 2);
        c.receipts_mut().retain(|_, r| r["status"] == "0x1");
    });
    mine_sent(&chain, "0x1");
    wait_step(&edge, &order_id, "released").await;
    edge.shutdown().await;
}
