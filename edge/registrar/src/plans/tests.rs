use super::*;

#[test]
fn every_kind_has_its_own_plan() {
    for kind in [Kind::Storage, Kind::Compute, Kind::Vm] {
        assert_eq!(plan(kind).kind, kind);
    }
    assert_eq!(PLANS.len(), 3);
}

#[test]
fn the_operator_rate_applies_except_to_machines() {
    assert_eq!(plan(Kind::Storage).fee_bps(400), 400);
    assert_eq!(plan(Kind::Compute).fee_bps(250), 250);
    assert_eq!(plan(Kind::Vm).fee_bps(400), 5_000);
    assert_eq!(plan(Kind::Vm).fee_bps(0), 5_000);
    assert_eq!(plan(Kind::Storage).fee_bps(9_000), MAX_FEE_BPS);
}

#[test]
fn a_paid_order_lasts_a_month() {
    for p in &PLANS {
        assert_eq!(p.expiry(1_000), 1_000 + 30 * 24 * 3600);
    }
}
