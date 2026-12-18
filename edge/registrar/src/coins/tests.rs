use super::*;
use serde_json::json;

fn btc_price() -> u128 {
    60_000_000_000
} // $60,000.000000

fn quote(usd_cents: u64) -> Quote {
    Quote::new(Coin::Btc, usd_cents, btc_price(), 1_000).expect("quote")
}

fn got(amount: u128, confirmations: u64, first_seen: u64) -> Received {
    Received {
        tx: format!("tx{amount}-{first_seen}"),
        amount,
        confirmations,
        first_seen,
    }
}

#[test]
fn prices_parse_without_floats() {
    assert_eq!(parse_micros("67123.45"), Some(67_123_450_000));
    assert_eq!(parse_micros("0.1234567"), Some(123_456));
    assert_eq!(parse_micros("150"), Some(150_000_000));
    assert_eq!(parse_micros(".5"), Some(500_000));
    assert_eq!(parse_micros("-1"), None);
    assert_eq!(parse_micros("1e5"), None);
    assert_eq!(parse_micros(""), None);
    assert_eq!(parse_micros("."), None);
}

#[test]
fn each_source_reply_is_read() {
    let kraken = json!({"error": [], "result": {"XXBTZUSD": {"c": ["67123.40000", "0.01"]}}});
    assert_eq!(
        PriceSource::kraken().read(Coin::Btc, &kraken),
        Some(67_123_400_000)
    );
    let refused = json!({"error": ["EQuery:Unknown asset pair"]});
    assert_eq!(PriceSource::kraken().read(Coin::Btc, &refused), None);
    let gecko = json!({"monero": {"usd": 161.37}});
    assert_eq!(
        PriceSource::coingecko().read(Coin::Xmr, &gecko),
        Some(161_370_000)
    );
    assert_eq!(PriceSource::coingecko().read(Coin::Zec, &gecko), None);
    let zero = json!({"zcash": {"usd": 0}});
    assert_eq!(PriceSource::coingecko().read(Coin::Zec, &zero), None);
}

#[test]
fn two_sources_must_agree_within_one_percent() {
    assert_eq!(agree(&[100_000_000, 100_900_000]), Ok(100_450_000));
    assert_eq!(agree(&[100_000_000, 101_000_000]), Ok(100_500_000));
    assert_eq!(
        agree(&[100_000_000, 101_000_001]),
        Err(PriceError::Disagree)
    );
    assert_eq!(agree(&[100_000_000]), Err(PriceError::TooFew));
    assert_eq!(agree(&[0, 1]), Err(PriceError::TooFew));
}

#[test]
fn amounts_round_up_for_the_seller() {
    // $6.00 at $60,000 is exactly 10,000 sat.
    assert_eq!(amount_for(Coin::Btc, 600, btc_price()), Some(10_000));
    // $6.01 is 10,016.66… sat, so 10,017.
    assert_eq!(amount_for(Coin::Btc, 601, btc_price()), Some(10_017));
    // Monero has twelve decimals: $9.00 at $150 is 0.06 XMR.
    assert_eq!(
        amount_for(Coin::Xmr, 900, 150_000_000),
        Some(60_000_000_000)
    );
    assert_eq!(amount_for(Coin::Zec, 0, 1), None);
    assert_eq!(amount_for(Coin::Zec, 1, 0), None);
    assert_eq!(format_amount(Coin::Btc, 150_000), "0.00150000");
    assert_eq!(format_amount(Coin::Xmr, 60_000_000_000), "0.060000000000");
}

mod payments;
