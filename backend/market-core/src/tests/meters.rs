//! Which meters and hourly limits leave the box.

use super::*;

#[test]
fn a_quote_names_a_model_and_an_hourly_limit_the_edge_takes() {
    let quote = |model: &str, network: Option<&str>, spend| Op::TapQuote {
        model: model.to_string(),
        network: network.map(str::to_string),
        spend_per_hour: spend,
    };
    assert!(quote("llama-70b", None, 500_000).validate().is_ok());
    assert!(quote(
        "qwen3-235b",
        Some("base"),
        Amount::LeastSpendPerHour.value()
    )
    .validate()
    .is_ok());
    assert!(quote("m", Some("solana"), Amount::MostSpendPerHour.value())
        .validate()
        .is_ok());
    for bad in ["", "Llama", "llama_70b", "../x", "a b", &"a".repeat(65)] {
        assert_eq!(
            quote(bad, None, 500_000).validate(),
            Err("model is not a model id"),
            "{bad:?}"
        );
    }
    assert!(quote("m", None, Amount::LeastSpendPerHour.value() - 1)
        .validate()
        .is_err());
    assert!(quote("m", None, Amount::MostSpendPerHour.value() + 1)
        .validate()
        .is_err());
    assert!(quote("m", Some("../x"), 500_000).validate().is_err());
    assert!(Op::LlmModels {
        network: Some("Base".to_string())
    }
    .validate()
    .is_err());
    assert!(Op::LlmModels { network: None }.validate().is_ok());
}

#[test]
fn a_meter_is_one_the_edge_made() {
    let stop = |m: &str| Op::TapStop {
        meter: m.to_string(),
        wallet: None,
    };
    assert!(stop(meter()).validate().is_ok());
    let stop_with = |wallet: &str| Op::TapStop {
        meter: meter().to_string(),
        wallet: Some(wallet.to_string()),
    };
    assert!(stop_with(wallet()).validate().is_ok());
    assert_eq!(
        stop_with("wallet").validate(),
        Err("wallet is not a wallet address")
    );
    let confirm = |wallet: &str| Op::TapConfirm {
        meter: meter().to_string(),
        wallet: wallet.to_string(),
    };
    assert!(confirm(wallet()).validate().is_ok());
    assert!(confirm("EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v")
        .validate()
        .is_ok());
    for bad in [
        "",
        "0x12",
        "wallet",
        "0xZZ00000000000000000000000000000000000000",
    ] {
        assert_eq!(
            confirm(bad).validate(),
            Err("wallet is not a wallet address"),
            "{bad:?}"
        );
    }
    let sent: Value =
        serde_json::from_str(&confirm(wallet()).body("appliance-1", "tok").unwrap()).unwrap();
    assert_eq!(sent["meter"], meter());
    assert_eq!(sent["wallet"], wallet());
    for bad in [
        "",
        "mtr_",
        "ord_ab12",
        "mtr_AB12",
        "mtr_../x",
        "mtr_ab 12",
        &format!("mtr_{}", "a".repeat(49)),
    ] {
        assert!(stop(bad).validate().is_err(), "{bad:?}");
        assert!(Op::TapConfirm {
            meter: bad.to_string(),
            wallet: wallet().to_string(),
        }
        .validate()
        .is_err());
        assert!(Op::LlmChat(ask(bad, &[("user", "hi")])).validate().is_err());
    }
}
