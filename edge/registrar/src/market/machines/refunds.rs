//! What the buyer of a machine nothing runs gets back from the escrow.

use crate::machines::Place;
use crate::market::{Escrow, EscrowStep, Kind, MarketState, Order};
use crate::slots::{refund_offline, refund_undelivered, Presence};

/// Ten days into a slot of thirty, with the seller offline for two of them.
struct OfflineSeller {
    state: MarketState,
    now: u64,
}

impl OfflineSeller {
    fn new() -> Self {
        let day = 24 * 60 * 60;
        let order: Order = serde_json::from_value(serde_json::json!({
            "id": "ord", "listing_id": "lst_vm", "buyer": "buyer", "seller": "seller",
            "kind": "vm", "quantity": 1, "unit_price": 3_000, "amount": 3_000,
            "fee": 1_500, "currency": "usd", "status": "paid", "created_at": day,
            "paid_at": day, "expires_at": 31 * day,
            "vm": { "image": "ubuntu-24.04", "name": "web", "created": true },
            "escrow": { "network": "base", "deposit": 1, "step": "held" },
        }))
        .expect("an order an older edge wrote");
        let mut state = MarketState::default();
        state.orders.insert(order.id.clone(), order);
        let away = Presence {
            seen_at: Some(9 * day),
            streak: 2 * day,
            offline: 2 * day,
        };
        state.presence.insert("seller".into(), away);
        Self {
            state,
            now: 11 * day,
        }
    }

    fn pass(&mut self) -> Escrow {
        refund_offline(&mut self.state, self.now, 24 * 60 * 60);
        refund_undelivered(&mut self.state, self.now);
        self.state.orders["ord"].escrow.clone().expect("escrow")
    }
}

#[test]
fn a_machine_an_older_edge_ran_is_refunded_whole_though_its_seller_is_offline() {
    let mut sale = OfflineSeller::new();
    assert_eq!(sale.state.orders["ord"].kind, Kind::Vm);
    let escrow = sale.pass();
    assert_eq!(escrow.step, EscrowStep::Refund);
    assert_eq!(escrow.refund, None);
}

#[test]
fn a_machine_that_ran_until_its_box_went_away_is_split() {
    let mut sale = OfflineSeller::new();
    let order = sale.state.orders.get_mut("ord").expect("the order");
    let vm = order.vm.as_mut().expect("a machine order");
    vm.ran = true;
    vm.places = vec![Place {
        slot: 0,
        edge_port: 24000,
    }];
    let escrow = sale.pass();
    assert_eq!(escrow.step, EscrowStep::Split);
    assert_eq!(escrow.refund, Some(2_200));
}
