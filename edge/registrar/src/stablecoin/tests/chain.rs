use super::*;

fn word(address: &str) -> Value {
    json!(format!("0x000000000000000000000000{}", &address[2..]))
}

#[test]
fn the_endpoint_must_be_this_chain_and_the_contract_this_config() {
    let o = opts();
    let usdc = word(USDC_BASE_SEPOLIA);
    let treasury = word(&o.treasury);
    assert_eq!(
        endpoint_matches(&o, &json!("0x14a34"), &usdc, &treasury),
        Ok(())
    );
    // A Base (mainnet) endpoint behind a Sepolia config, or the reverse.
    assert_eq!(
        endpoint_matches(&o, &json!("0x2105"), &usdc, &treasury),
        Err("the chain endpoint is on a different chain")
    );
    // A LososPay deployed over some other token.
    assert_eq!(
        endpoint_matches(
            &o,
            &json!("0x14a34"),
            &word("0x5555555555555555555555555555555555555555"),
            &treasury
        ),
        Err("the pay contract does not pull Circle's USDC")
    );
    assert_eq!(
        endpoint_matches(&o, &json!("0x14a34"), &usdc, &word(USDC_BASE_SEPOLIA)),
        Err("the pay contract pays a different treasury")
    );
}

#[test]
fn a_payment_needs_a_block_on_top_of_its_own() {
    let receipt = json!({ "blockNumber": "0x64" });
    assert_eq!(
        confirmed(&receipt, &json!("0x64")),
        Err("the payment is waiting for another block")
    );
    assert_eq!(confirmed(&receipt, &json!("0x65")), Ok(()));
    assert_eq!(
        confirmed(&json!({}), &json!("0x65")),
        Err("the transaction is not in a block yet")
    );
}

#[test]
fn selectors_are_the_solidity_ones() {
    assert_eq!(selector("usdc()"), "0x3e413bee");
    assert_eq!(selector("treasury()"), "0x61d027b3");
    assert_eq!(selector("releaser()"), "0x02691bcb");
}
