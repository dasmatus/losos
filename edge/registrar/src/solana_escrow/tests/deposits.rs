use super::*;

#[test]
fn a_deposit_matches_only_its_order() {
    let d = DepositData {
        config: [1; 32],
        payer: [2; 32],
        seller: [3; 32],
        order: [4; 32],
        gross: 20_000_000,
        fee: 4_000_000,
        deadline: 1_900_000_000,
        paid_at: 1_800_000_000,
        buyer_box: [5; 32],
        seller_box: [6; 32],
    };
    let want = ExpectedDeposit {
        program: String::new(),
        config: [1; 32],
        seller: [3; 32],
        order_id_hash: [4; 32],
        gross: 20_000_000,
        fee: 4_000_000,
        deadline: 1_900_000_000,
        buyer_box: [5; 32],
        seller_box: [6; 32],
    };
    assert_eq!(deposit_matches(&d, &want), Ok(()));
    for (bad, why) in [
        (
            DepositData {
                config: [9; 32],
                ..d
            },
            "the payment went to a different escrow",
        ),
        (
            DepositData {
                order: [9; 32],
                ..d
            },
            "the transaction does not pay this order",
        ),
        (
            DepositData {
                seller: [9; 32],
                ..d
            },
            "the payment went to a different seller",
        ),
        (
            DepositData { gross: 1, ..d },
            "the payment amount is not the order's",
        ),
        (
            DepositData { fee: 0, ..d },
            "the payment amount is not the order's",
        ),
        (
            DepositData { deadline: 1, ..d },
            "the payment's refund deadline is not the order's",
        ),
        // The buyer's own second key as the seller's box would hold two
        // of the three keys.
        (
            DepositData {
                seller_box: [9; 32],
                ..d
            },
            "the payment names other boxes than the invoice",
        ),
        (
            DepositData {
                buyer_box: [6; 32],
                seller_box: [5; 32],
                ..d
            },
            "the payment names other boxes than the invoice",
        ),
    ] {
        assert_eq!(deposit_matches(&bad, &want), Err(why));
    }
}

#[test]
fn the_pay_instruction_names_the_deposit() {
    let program = "LosEscrow1111111111111111111111111111111111";
    let tx = |data: &str, err: Value| {
        json!({
            "meta": { "err": err },
            "transaction": { "message": { "instructions": [
                { "programId": program, "accounts": ["a", "b", "c", "DEP", "v"], "data": data }
            ] } }
        })
    };
    let pay = base58_encode(&[PAY, 0, 0]);
    let release = base58_encode(&[RELEASE]);
    assert_eq!(
        deposit_of(&tx(&pay, Value::Null), program).as_deref(),
        Ok("DEP")
    );
    assert_eq!(
        deposit_of(&tx(&release, Value::Null), program),
        Err("the transaction does not pay the escrow")
    );
    assert_eq!(
        deposit_of(
            &tx(&pay, json!({"InstructionError": [0, {"Custom": 1}]})),
            program
        ),
        Err("the transaction failed")
    );
    assert_eq!(
        deposit_of(
            &tx(&pay, Value::Null),
            "Other111111111111111111111111111111111111"
        ),
        Err("the transaction does not pay the escrow")
    );
}

#[test]
fn a_status_is_done_only_when_confirmed_without_error() {
    assert_eq!(landed(&Value::Null), Landed::Unknown);
    assert_eq!(
        landed(&json!({"err": null, "confirmationStatus": "processed"})),
        Landed::Unknown
    );
    assert_eq!(
        landed(&json!({"err": null, "confirmationStatus": "confirmed"})),
        Landed::Done
    );
    assert_eq!(
        landed(&json!({"err": null, "confirmationStatus": "finalized"})),
        Landed::Done
    );
    assert_eq!(
        landed(
            &json!({"err": {"InstructionError": [2, {"Custom": 8}]}, "confirmationStatus": "confirmed"})
        ),
        Landed::Failed
    );
}
