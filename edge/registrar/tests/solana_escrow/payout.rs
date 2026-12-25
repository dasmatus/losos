//! A payment held in the escrow, and paid out once its slot is over.

use super::cases::World;
use super::common::Edge;
use super::{
    a_nonce, aged, boxes_sign, confirm, deposit_address, exists, ledger, sign_until, usdc_of,
    wait_step, wait_until, wait_volume, waits_for_a_box, DAY,
};
use losos_registrar::solana::base58_encode;
use serde_json::Value;

/// The real payment is held, and a second one for the paid order goes
/// straight back. The deposit it is held in.
pub(super) async fn held_and_refunded_twice(
    world: &World<'_>,
    edge: &Edge,
    invoice: &Value,
) -> [u8; 32] {
    let order_id = invoice["order_id"].as_str().unwrap();
    let gross: u64 = invoice["gross"].as_str().unwrap().parse().unwrap();
    let before = usdc_of(world.url(), &world.buyer().key()).await;
    let paid = world.pay(invoice, &world.seller().key(), 4).await;
    assert_eq!(
        usdc_of(world.url(), &world.buyer().key()).await,
        before - gross
    );
    let (status, body) = confirm(edge, order_id, &paid).await;
    assert_eq!(status, 204, "{body}");
    // Reporting it again changes nothing.
    assert_eq!(confirm(edge, order_id, &paid).await.0, 204);
    let held = wait_step(edge, order_id, "held").await;
    let deposit = deposit_address(&world.treasury().key(), &a_nonce(4));
    assert_eq!(held["escrow"]["account"], base58_encode(&deposit), "{held}");
    wait_volume(edge, order_id).await;
    let twice = world.pay(invoice, &world.seller().key(), 5).await;
    let (status, body) = confirm(edge, order_id, &twice).await;
    assert_eq!(status, 409, "{body}");
    assert!(body.contains("already paid"), "{body}");
    let stray = deposit_address(&world.treasury().key(), &a_nonce(5));
    // Its refund waits for the buyer's box, which the stray pays.
    wait_until("the stray refund", || async {
        boxes_sign(edge).await;
        !exists(world.url(), &stray).await
    })
    .await;
    assert_eq!(
        usdc_of(world.url(), &world.buyer().key()).await,
        before - gross
    );
    // Nobody is paid yet: the slot is still running.
    assert_eq!(usdc_of(world.url(), &world.seller().key()).await, 0);
    assert!(exists(world.url(), &deposit).await);
    deposit
}

/// The slot is over: the seller and the treasury are paid once the
/// seller's box agrees, and the deposit's rent goes back to the buyer.
pub(super) async fn released_when_the_slot_is_over(
    world: &World<'_>,
    edge: Edge,
    invoice: &Value,
    deposit: &[u8; 32],
) {
    let order_id = invoice["order_id"].as_str().unwrap();
    let gross: u64 = invoice["gross"].as_str().unwrap().parse().unwrap();
    let fee: u64 = invoice["fee"].as_str().unwrap().parse().unwrap();
    let buyer_sol = world.lamports(world.buyer().key()).await;
    let ledger_then = aged(ledger(&edge), 31 * DAY + 60);
    edge.shutdown().await;
    let edge = world
        .start("sol-escrow-later", Some(&ledger_then), world.swarm())
        .await;
    waits_for_a_box(world.url(), &edge, order_id, deposit).await;
    sign_until(&edge, order_id, "released").await;
    assert_eq!(
        usdc_of(world.url(), &world.seller().key()).await,
        gross - fee
    );
    assert_eq!(usdc_of(world.url(), &world.treasury().key()).await, fee);
    assert!(!exists(world.url(), deposit).await);
    let rent_back = world.lamports(world.buyer().key()).await > buyer_sol;
    assert!(rent_back, "the deposit's rent came back");
    edge.shutdown().await;
}
