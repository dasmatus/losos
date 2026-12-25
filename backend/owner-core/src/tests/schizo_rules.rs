use alloc::format;
use alloc::string::ToString as _;

use crate::schizo::{Duress, MarketRoute, Onion, Refused, TorSetting};

#[test]
fn the_full_form_needs_a_code_that_is_not_the_password() {
    let long = "1".repeat(129);
    let wanted = |code, is_password| Duress::wanted(true, code, || is_password);
    assert_eq!(wanted(None, false), Err(Refused::DuressMissing));
    assert_eq!(wanted(Some("12345"), false), Err(Refused::DuressLength));
    assert_eq!(
        wanted(Some(long.as_str()), false),
        Err(Refused::DuressLength)
    );
    assert_eq!(
        wanted(Some("hunter22"), true),
        Err(Refused::DuressIsPassword)
    );
    assert_eq!(wanted(Some("482916"), false), Ok(Some("482916")));
    assert_eq!(Duress::wanted(false, Some("1"), || true), Ok(None));
    assert_eq!(
        Refused::DuressLength.to_string(),
        "the duress code must be 6 to 128 characters long"
    );
}

#[test]
fn tor_goes_into_the_overrides_once() {
    let body = "{ ... }:\n{\n  losos.hostName = \"box\";\n}\n";
    let with = TorSetting::added_to(body).unwrap();
    assert_eq!(
        with,
        "{ ... }:\n{\n  losos.hostName = \"box\";\n  losos.hidden.tor.enable = true;\n}\n"
    );
    assert_eq!(TorSetting::added_to(&with), None);
    let off = with.replace("= true", "= false");
    assert_eq!(TorSetting::added_to(&off).unwrap(), with);
}

#[test]
fn onions() {
    let good = format!("{}.onion", "a2".repeat(28));
    assert!(Onion::is_valid(&good));
    assert!(!Onion::is_valid(&format!("{}.onion", "A".repeat(56))));
    assert!(!Onion::is_valid("short.onion"));
    let listed = format!(r#"{{"front":{{"tor":"{good}"}}}}"#);
    assert_eq!(Onion::of_box(listed.as_bytes()), Some(good));
    assert_eq!(Onion::of_box(br#"{"front":{"tor":"x"}}"#), None);
}

#[test]
fn market_routes() {
    for path in [
        "/api/market",
        "/api/market/orders",
        "/api/vms",
        "/api/vms/images",
    ] {
        assert!(MarketRoute::covers(path), "{path}");
    }
    for path in ["/api/marketing", "/api/vmsx", "/api/machines", "/api/me"] {
        assert!(!MarketRoute::covers(path), "{path}");
    }
}
