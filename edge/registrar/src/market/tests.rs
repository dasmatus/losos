use super::*;

mod debts;
mod ledgers;
mod machines;
mod quoting;

fn order(id: &str, status: OrderStatus, qty: u64, created_at: u64) -> Order {
    Order {
        id: id.to_string(),
        listing_id: "lst_1".to_string(),
        buyer: "b".to_string(),
        seller: "s".to_string(),
        kind: Kind::Storage,
        quantity: qty,
        unit_price: 100,
        amount: qty * 100,
        fee: fee_for(qty * 100, DEFAULT_FEE_BPS),
        currency: "eur".to_string(),
        status,
        created_at,
        paid_at: None,
        expires_at: None,
        storage: None,
        vm: None,
        tx_hash: None,
        pay_to: None,
        pay_to_solana: None,
        paid_network: None,
        coin: None,
        escrow: None,
        fee_offset: 0,
        offset_collected: false,
        offline_base: 0,
        boxes: None,
    }
}

pub(super) fn paid(id: &str, kind: Kind, qty: u64, buyer: &str, expires_at: Option<u64>) -> Order {
    let mut o = order(id, OrderStatus::Paid, qty, 0);
    o.kind = kind;
    o.buyer = buyer.to_string();
    o.paid_at = Some(0);
    o.expires_at = expires_at;
    o
}

pub(super) fn state_of(orders: Vec<Order>) -> MarketState {
    let mut st = MarketState::default();
    for o in orders {
        st.orders.insert(o.id.clone(), o);
    }
    st
}

#[test]
fn entitlements_sum_live_paid_orders_per_buyer() {
    let st = state_of(vec![
        paid("ord_a", Kind::Storage, 5, "b", Some(100)),
        paid("ord_b", Kind::Storage, 7, "b", Some(50)),
        paid("ord_c", Kind::Compute, 3, "b", None),
        paid("ord_d", Kind::Storage, 99, "other", Some(100)),
        order("ord_e", OrderStatus::Pending, 99, 0),
    ]);
    let e = entitlements(&st, "b", 10);
    assert_eq!(e.storage_gib, 12);
    assert_eq!(e.compute_vcpu_hours, 3);
    assert_eq!(e.next_expiry, Some(50));
}

#[test]
fn a_lapsed_order_stops_counting_and_frees_its_units() {
    let st = state_of(vec![paid("ord_a", Kind::Storage, 5, "b", Some(100))]);
    assert_eq!(entitlements(&st, "b", 99).storage_gib, 5);
    assert_eq!(reserved(&st, "lst_1", 99), 5);
    assert_eq!(entitlements(&st, "b", 100), Entitlements::default());
    assert_eq!(reserved(&st, "lst_1", 100), 0);
}

fn listing(id: &str, active: bool) -> Listing {
    Listing {
        id: id.to_string(),
        seller: "s".to_string(),
        kind: Kind::Storage,
        unit_price: 100,
        capacity: 10,
        active,
        created_at: 0,
    }
}

pub(super) fn opts_at(file: &Path) -> MarketOpts {
    MarketOpts {
        state_file: file.to_string_lossy().into_owned(),
        currency: "eur".into(),
        fee_bps: DEFAULT_FEE_BPS,
        storage: crate::storage::Links::default(),
        hardware_catalogue: None,
        vms: None,
        usdc: crate::stablecoin::testing::sepolia_opts(),
        btc: None,
        xmr: None,
        zec: None,
        coin_fee_limit: DEFAULT_COIN_FEE_LIMIT,
        offline_refund_secs: crate::slots::DEFAULT_OFFLINE_SECS,
        direct_pay: true,
    }
}
