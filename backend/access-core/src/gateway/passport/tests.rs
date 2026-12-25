use alloc::{collections::BTreeMap, format, string::ToString};

use super::*;

fn statement(url: &str, edge_key: &str) -> Statement {
    let address = "0x52908400098527886E0F7030069857D2E4169EE7";
    Statement::build()
        .url(url.into())
        .edge_key(edge_key.into())
        .owner_payouts(BTreeMap::from([("base".to_string(), address.to_string())]))
        .not_after(2_000_000_000)
        .done()
}

#[test]
fn the_statement_has_one_spelling() {
    let s = statement("https://gw.example.net", &"0f".repeat(32));
    assert_eq!(Statement::parse(&s.render()).unwrap(), s);
    let text = s.render();
    for broken in [
        text.replace("url: ", "url:"),
        text.replace('\n', "\r\n"),
        format!("{text}\n"),
        text.replace("edge-key: 0f", "edge-key: 0F"),
        text.replace("not-after", "expires"),
        text.replace("0x5290", "0xZZ90"),
        text.replace("https://gw.example.net", "https://gw.example.net/"),
        format!("{text}owner-payout base: 0x52908400098527886E0F7030069857D2E4169EE7\n"),
    ] {
        assert!(Statement::parse(&broken).is_err(), "{broken:?}");
    }
}

#[test]
fn a_statement_holds_until_its_last_second() {
    let text = statement("https://gw.example.net", &"0f".repeat(32)).render();
    assert!(Statement::in_force(&text, 1_999_999_999).is_ok());
    assert_eq!(
        Statement::in_force(&text, 2_000_000_000),
        Err(PassportError::Expired)
    );
}

#[test]
fn addresses_are_shaped_per_network() {
    let ok = |network, address| Payout::new(network, address).address_ok();
    assert!(ok("base", "0x52908400098527886E0F7030069857D2E4169EE7"));
    assert!(!ok("base", "52908400098527886E0F7030069857D2E4169EE7"));
    assert!(ok("solana", "7EcDhSYGxXyscszYEp35KHN8vvw3svAuLKTzXwCFLtV"));
    assert!(!ok("solana", "0x52908400098527886E0F7030069857D2E4169EE7"));
    assert!(
        Payout::network_ok("arbitrum") && !Payout::network_ok("Base") && !Payout::network_ok("")
    );
}
