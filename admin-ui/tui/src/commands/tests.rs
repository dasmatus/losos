use super::*;

#[test]
fn eth_is_exact() {
    assert_eq!(format_eth("0"), "0 ETH");
    assert_eq!(format_eth("1000000000000000000"), "1 ETH");
    assert_eq!(format_eth("1234567890000000000"), "1.234567 ETH");
    assert_eq!(format_eth("500000000000000"), "0.0005 ETH");
    assert_eq!(format_eth("x"), "x wei");
    assert_eq!(format_sol("0"), "0 SOL");
    assert_eq!(format_sol("1000000000"), "1 SOL");
    assert_eq!(format_sol("2039280"), "0.002039 SOL");
    assert_eq!(format_sol("x"), "x lamports");
}

#[test]
fn tokens_have_one_shape() {
    let good = format!("losos_pat_{}_{}", "0123abcd", "a".repeat(40));
    assert!(is_token(&good));
    assert!(!is_token(&good.to_uppercase()));
    assert!(!is_token(&format!("losos_pat_0123abcd_{}", "a".repeat(39))));
    assert!(!is_token("losos_pat_"));
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn a_pin_reads_in_groups() {
    assert_eq!(group_pin("abcdef0123"), "ABCD EF01 23");
}
