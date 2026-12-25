use super::*;
use crate::Names;

#[test]
fn a_server_name_never_leads_back_into_this_box() {
    for ip in [
        "127.0.0.1",
        "0.0.0.0",
        "169.254.1.1",
        "::1",
        "fe80::1",
        "::ffff:127.0.0.1",
        "224.0.0.251",
    ] {
        assert!(!ServerName::may_be_at(ip.parse().unwrap()), "{ip}");
    }
    for ip in ["192.168.1.20", "10.0.0.5", "203.0.113.7", "fd00::5"] {
        assert!(ServerName::may_be_at(ip.parse().unwrap()), "{ip}");
    }
}

#[test]
fn addresses_split_and_become_logins_no_box_account_can_have() {
    assert_eq!(
        PersonId::split("@eva:kitchenbox.local"),
        Some(("eva", "kitchenbox.local"))
    );
    assert_eq!(
        PersonId::login("@eva:kitchenbox.local").as_deref(),
        Some("eva@kitchenbox.local")
    );
    assert!(Names::owner("eva@kitchenbox.local").is_err());
    assert_eq!(
        PersonId::split("@eva:box.example:8448"),
        Some(("eva", "box.example:8448"))
    );
    for bad in [
        "eva:kitchenbox.local",
        "@:kitchenbox.local",
        "@Eva:kitchenbox.local",
        "@eva",
        "@eva:",
        "@eva:-bad.local",
        "@eva:box.local:99999",
        "@eva:box..local",
        "@e va:box.local",
    ] {
        assert_eq!(PersonId::split(bad), None, "{bad}");
    }
}
