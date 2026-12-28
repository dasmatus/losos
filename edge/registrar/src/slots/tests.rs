use super::*;
use crate::market::{Escrow, Kind, ENTITLEMENT_SECS};

mod paying;
mod refunds;
mod sales;
mod volumes;

fn paid_amount() -> u64 {
    1_000_000
}

fn day() -> u64 {
    24 * 60 * 60
}

fn order(id: &str, seller: &str, amount: u64) -> Order {
    Order::build()
        .id(id.into())
        .listing_id("lst_1".into())
        .buyer("buyer".into())
        .seller(seller.into())
        .kind(Kind::Compute)
        .quantity(1)
        .unit_price(amount)
        .amount(amount)
        .fee(amount / 25)
        .currency("usd".into())
        .status(OrderStatus::Paid)
        .created_at(paid_amount())
        .paid_at(Some(paid_amount()))
        .expires_at(Some(paid_amount() + ENTITLEMENT_SECS))
        .storage(None)
        .vm(None)
        .tx_hash(None)
        .pay_to(None)
        .pay_to_solana(None)
        .paid_network(None)
        .coin(None)
        .escrow(Some(
            Escrow::build()
                .network("base".into())
                .deposit(1)
                .account(None)
                .deadline(None)
                .step(EscrowStep::Held)
                .reason(None)
                .tx(None)
                .sent_at(None)
                .refund(None)
                .keys(None)
                .approval(None)
                .done(),
        ))
        .fee_offset(0)
        .offset_collected(false)
        .offline_base(0)
        .boxes(None)
        .done()
}

fn state_of(orders: Vec<Order>) -> MarketState {
    let mut state = MarketState::default();
    for o in orders {
        state.orders_mut().insert(o.id().clone(), o);
    }
    state
}

fn online(ids: &[&str]) -> BTreeSet<String> {
    ids.iter().map(|s| (*s).to_string()).collect()
}

/// Run passes every `step` seconds from `from` to `to` with `seller`
/// offline, and return the state.
fn offline_for(state: &mut MarketState, from: u64, to: u64, step: u64) {
    let mut t = from;
    while t <= to {
        observe(state, &online(&[]), t, true, 600);
        t += step;
    }
}

/// A held storage order whose server has answered, so its volume is the
/// edge's to check.
fn storage(id: &str, seller: &str, amount: u64) -> Order {
    let mut o = order(id, seller, amount);
    o.set_kind(Kind::Storage);
    o.set_storage(Some(
        crate::storage::StorageOrder::build()
            .berth(crate::storage::Berth::new(crate::machines::Place::new(
                0, 25000,
            )))
            .stage(crate::storage::Stage::Made)
            .answered(true)
            .done(),
    ));
    o
}
