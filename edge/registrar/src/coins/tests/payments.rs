use super::*;

#[test]
fn deeper_blocks_for_bigger_orders() {
    assert_eq!(confirmations_for(Coin::Btc, 600), 1);
    assert_eq!(confirmations_for(Coin::Btc, 50_000), 2);
    assert_eq!(confirmations_for(Coin::Btc, 1_000_000), 6);
    assert_eq!(confirmations_for(Coin::Zec, 600), 3);
    assert_eq!(confirmations_for(Coin::Xmr, 600), 10);
    assert!(Coin::ORDERS
        .iter()
        .all(|&c| confirmations_for(c, u64::MAX) >= confirmations_for(c, 1)));
}

#[test]
fn nothing_seen_is_waiting() {
    assert_eq!(Settlement::of(&quote(600), &[], None), Settlement::Waiting);
}

#[test]
fn a_payment_in_the_mempool_is_seen_and_does_not_lapse() {
    let q = quote(600);
    let s = Settlement::of(&q, &[got(10_000, 0, 1_100)], None);
    assert_eq!(s, Settlement::Seen { paid: 10_000 });
}

#[test]
fn short_payments_add_up() {
    let q = quote(600);
    assert_eq!(
        Settlement::of(&q, &[got(4_000, 1, 1_100)], None),
        Settlement::Underpaid {
            paid: 4_000,
            due: 10_000
        }
    );
    // An exchange that pays in pieces: counted together.
    assert_eq!(
        Settlement::of(&q, &[got(4_000, 2, 1_100), got(6_000, 1, 1_200)], None),
        Settlement::Paid {
            paid: 10_000,
            extra: 0
        }
    );
}

#[test]
fn a_big_order_waits_for_its_blocks() {
    let q = quote(100_000); // $1,000 → three blocks
    let s = Settlement::of(&q, &[got(q.amount, 2, 1_100)], None);
    assert_eq!(
        s,
        Settlement::Confirming {
            paid: q.amount,
            confirmations: 2,
            required: 3
        }
    );
    assert!(Settlement::of(&q, &[got(q.amount, 3, 1_100)], None).is_paid());
}

#[test]
fn a_fresh_top_up_does_not_hold_back_a_covered_order() {
    let q = quote(600);
    let s = Settlement::of(&q, &[got(10_000, 1, 1_100), got(500, 0, 1_300)], None);
    assert_eq!(
        s,
        Settlement::Paid {
            paid: 10_500,
            extra: 500
        }
    );
}

#[test]
fn overpaid_is_recorded() {
    let q = quote(600);
    assert_eq!(
        Settlement::of(&q, &[got(12_000, 1, 1_100)], None),
        Settlement::Paid {
            paid: 12_000,
            extra: 2_000
        }
    );
}

#[test]
fn late_payment_within_one_percent_of_a_fresh_quote_completes() {
    let q = quote(600);
    let late = q.pay_before + 60;
    // The price rose 0.5%: the same amount is 0.5% short now.
    let fresh = Quote::new(Coin::Btc, 600, btc_price() * 1000 / 1005, late).expect("fresh");
    assert!(Settlement::of(&q, &[got(10_000, 1, late)], Some(&fresh)).is_paid());
}

#[test]
fn late_payment_far_off_a_fresh_quote_is_offered_the_new_price() {
    let q = quote(600);
    let late = q.pay_before + 60;
    // The coin fell 10%: the buyer now owes more.
    let fresh = Quote::new(Coin::Btc, 600, btc_price() * 9 / 10, late).expect("fresh");
    assert_eq!(
        Settlement::of(&q, &[got(10_000, 1, late)], Some(&fresh)),
        Settlement::Late {
            paid: 10_000,
            due_now: fresh.amount
        }
    );
    // Without a fresh price it waits rather than guessing.
    assert_eq!(
        Settlement::of(&q, &[got(10_000, 1, late)], None),
        Settlement::Repricing { paid: 10_000 }
    );
}

#[test]
fn a_late_top_up_is_measured_against_the_fresh_quote() {
    let q = quote(600);
    let late = q.pay_before + 60;
    let fresh = Quote::new(Coin::Btc, 600, btc_price(), late).expect("fresh");
    let s = Settlement::of(
        &q,
        &[got(6_000, 2, 1_100), got(4_000, 1, late)],
        Some(&fresh),
    );
    assert!(s.is_paid());
}

#[test]
fn payment_links_carry_the_exact_amount() {
    assert_eq!(
        payment_uri(Coin::Btc, "bc1qexample", 150_000, "LosOS order 1"),
        "bitcoin:bc1qexample?amount=0.0015&label=LosOS%20order%201"
    );
    assert_eq!(
        payment_uri(Coin::Xmr, "8Ab", 60_000_000_000, "o"),
        "monero:8Ab?tx_amount=0.06&tx_description=o"
    );
    assert_eq!(
        payment_uri(Coin::Zec, "u1x", 100_000_000, "o"),
        "zcash:u1x?amount=1&label=o"
    );
}
