use super::*;

fn found(order: &str, tx: &str, amount: u64, height: Option<u64>) -> Found {
    Found {
        order: order.to_string(),
        tx: tx.to_string(),
        amount,
        height,
        time: 1_000,
    }
}

fn view(op: &str, tip: u64, hashes: &[(u64, u8)], found: Vec<Found>) -> View {
    View {
        operator: op.to_string(),
        tip,
        hashes: hashes.iter().map(|(h, b)| (*h, vec![*b; 32])).collect(),
        found,
    }
}

#[test]
fn a_payment_counts_only_when_two_operators_agree() {
    let paid = found("o1", "aa", 500, Some(100));
    let honest_a = view("a", 105, &[(100, 1)], vec![paid.clone()]);
    let honest_b = view("b", 104, &[(100, 1)], vec![paid.clone()]);
    let got = agree(&[honest_a.clone(), honest_b.clone()], 2_000).expect("two operators");
    assert_eq!(got.tip, 104);
    assert_eq!(got.received["o1"][0].confirmations(), 5);
    assert_eq!(got.received["o1"][0].amount(), 500);

    // A liar alone is outvoted, whatever it shows.
    let liar = view(
        "c",
        200,
        &[(100, 1), (150, 9)],
        vec![
            paid.clone(),
            found("o1", "forged", 9_999, Some(150)),
            found("o2", "forged", 1, None),
        ],
    );
    let got = agree(&[honest_a.clone(), honest_b.clone(), liar.clone()], 2_000).unwrap();
    assert_eq!(got.tip, 105);
    assert_eq!(got.received["o1"].len(), 1);
    assert!(!got.received.contains_key("o2"));

    // Two servers of one operator are one vote.
    let same_op = view("a", 105, &[(100, 1)], vec![paid.clone()]);
    assert!(agree(&[honest_a.clone(), same_op], 2_000).is_none());

    // The same payment in blocks of different hashes is not agreed on.
    let fork = view("b", 104, &[(100, 2)], vec![paid.clone()]);
    let got = agree(&[honest_a.clone(), fork], 2_000).unwrap();
    assert!(got.received.is_empty());

    // A different amount in the same block is not the same payment.
    let other_amount = view(
        "b",
        104,
        &[(100, 1)],
        vec![found("o1", "aa", 400, Some(100))],
    );
    assert!(agree(&[honest_a, other_amount], 2_000)
        .unwrap()
        .received
        .is_empty());
}

#[test]
fn a_mempool_payment_is_seen_once_two_operators_show_it() {
    let pending = found("o1", "bb", 700, None);
    let a = view("a", 10, &[], vec![pending.clone()]);
    let b = view("b", 10, &[], vec![pending.clone()]);
    let got = agree(&[a.clone(), b], 5_000).unwrap();
    let r = &got.received["o1"][0];
    assert_eq!((r.confirmations(), r.first_seen()), (0, 5_000));
    // Mined on one, still pooled on the other: the block does not count
    // alone, the pool still shows it.
    let mined = view("b", 11, &[(11, 3)], vec![found("o1", "bb", 700, Some(11))]);
    let got = agree(&[a, mined], 5_000).unwrap();
    assert!(got.received.is_empty());
}

#[test]
fn txids_show_reversed() {
    assert_eq!(txid_hex(&[0x01, 0x02, 0xab]), "ab0201");
}
