//! A seller offline for a day, ten days into a slot: the escrow splits
//! the deposit, and the rest goes back to the buyer.

use serde_json::json;

use super::cases::World;
use super::{
    a_nonce, aged, confirm, deposit_address, exists, ledger, mesh, order, register_boxes,
    set_payout, sign_until, usdc_of, wait_volume, waits_for_a_box, DAY,
};

pub(super) async fn offline_seller_split(world: &World<'_>) {
    let edge = world.start("sol-escrow-offline", None, world.swarm()).await;
    set_payout(&edge, world.seller()).await;
    register_boxes(&edge).await;
    let invoice = order(&edge, 40).await;
    let order_id = invoice["order_id"].as_str().unwrap().to_string();
    let gross: u64 = invoice["gross"].as_str().unwrap().parse().unwrap();
    let paid = world.pay(&invoice, &world.seller().key(), 6).await;
    assert_eq!(confirm(&edge, &order_id, &paid).await.0, 204);
    wait_volume(&edge, &order_id).await;
    let (buyer_had, seller_had, treasury_had) = (
        usdc_of(world.url(), &world.buyer().key()).await,
        usdc_of(world.url(), &world.seller().key()).await,
        usdc_of(world.url(), &world.treasury().key()).await,
    );
    let offline = mesh().await;
    offline.engine().set_seller(false);
    let now = losos_registrar::market::now_secs();
    let mut later = aged(ledger(&edge), 10 * DAY);
    later["presence"] = json!({ "seller-box": { "streak": DAY - 100, "offline": DAY - 100 } });
    later["presence_tick"] = json!(now - 200);
    edge.shutdown().await;
    let edge = world
        .start("sol-escrow-offline-later", Some(&later), offline)
        .await;
    let held_in = deposit_address(&world.treasury().key(), &a_nonce(6));
    waits_for_a_box(world.url(), &edge, &order_id, &held_in).await;
    // The split pays the buyer back, so the buyer's box signs it.
    let split = sign_until(&edge, &order_id, "settled").await;
    assert_eq!(split["escrow"]["reason"], "sellerOffline", "{split}");
    let back = split["escrow"]["refund"].as_u64().unwrap() * 10_000;
    assert_eq!(back, 1_410_000, "{split}");
    let to_buyer = usdc_of(world.url(), &world.buyer().key()).await - buyer_had;
    let to_seller = usdc_of(world.url(), &world.seller().key()).await - seller_had;
    let to_treasury = usdc_of(world.url(), &world.treasury().key()).await - treasury_had;
    assert_eq!(to_buyer, back);
    assert_eq!(
        to_buyer + to_seller + to_treasury,
        gross,
        "every unit accounted for"
    );
    assert!(
        !exists(
            world.url(),
            &deposit_address(&world.treasury().key(), &a_nonce(6))
        )
        .await
    );
    edge.shutdown().await;
}
