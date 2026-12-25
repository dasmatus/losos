//! Domains, credentials and where the registrar is.

use super::*;

#[test]
fn the_registrar_must_be_https_because_the_token_travels_in_the_body() {
    assert!(Config::from_parts("https://register.losos.cfd/", "box", "/t").is_some());
    assert_eq!(
        *Config::from_parts("https://register.losos.cfd/", "box", "/t")
            .unwrap()
            .registrar_url(),
        "https://register.losos.cfd"
    );
    assert!(Config::from_parts("http://register.losos.cfd", "box", "/t").is_none());
    assert!(Config::from_parts("https://", "box", "/t").is_none());
}

#[test]
fn domain_operations_relay_to_the_domain_routes_with_the_name_in_the_body() {
    let add = Op::DomainAdd {
        domain: "cloud.example.org".to_string(),
    };
    assert!(add.validate().is_ok());
    assert_eq!(add.route(), ("POST", "/domains/add"));
    let body: Value = serde_json::from_str(&add.body("box", "tok").unwrap()).unwrap();
    assert_eq!(
        body,
        json!({ "appliance_id": "box", "token": "tok", "domain": "cloud.example.org" })
    );
    assert_eq!(Op::Domains.route(), ("POST", "/domains/list"));
    for bad in [
        "",
        "localhost",
        "Cloud.example.org",
        "a b.org",
        "x.org/../y",
        "é.org",
    ] {
        assert!(
            Op::DomainRemove {
                domain: bad.to_string()
            }
            .validate()
            .is_err(),
            "{bad:?}"
        );
    }
    let long = format!("{}.org", "a".repeat(250));
    assert!(Op::DomainAdd { domain: long }.validate().is_err());
}

#[test]
fn a_wallet_binding_carries_address_and_signature_or_nothing() {
    let address = format!("0x{}", "ab".repeat(20));
    let signature = format!("0x{}", "cd".repeat(65));
    let bind = Op::DomainWallet {
        address: Some(address.clone()),
        signature: Some(signature.clone()),
    };
    assert!(bind.validate().is_ok());
    assert_eq!(bind.route(), ("POST", "/domains/wallet"));
    let body: Value = serde_json::from_str(&bind.body("box", "tok").unwrap()).unwrap();
    assert_eq!(
        body,
        json!({ "appliance_id": "box", "token": "tok", "address": address, "signature": signature })
    );
    let unbind = Op::DomainWallet {
        address: None,
        signature: None,
    };
    assert!(unbind.validate().is_ok());
    let body: Value = serde_json::from_str(&unbind.body("box", "tok").unwrap()).unwrap();
    assert_eq!(body, json!({ "appliance_id": "box", "token": "tok" }));
    for (a, sig) in [
        (Some(address.clone()), None),
        (None, Some(signature.clone())),
        (Some("mattbox.eth".to_string()), Some(signature.clone())),
        (Some(address.clone()), Some("0x00".to_string())),
    ] {
        assert!(Op::DomainWallet {
            address: a,
            signature: sig
        }
        .validate()
        .is_err());
    }
}

#[test]
fn credentials_ride_in_the_body_and_browse_is_anonymous() {
    assert_eq!(Op::Browse.body("box", "tok"), None);
    let body: Value = serde_json::from_str(&Op::Account.body("box", "tok").unwrap()).unwrap();
    assert_eq!(body, json!({ "appliance_id": "box", "token": "tok" }));
    let body: Value = serde_json::from_str(
        &Op::Order {
            listing_id: "lst_1".to_string(),
            quantity: 4,
        }
        .body("box", "tok")
        .unwrap(),
    )
    .unwrap();
    assert_eq!(body["listing_id"], "lst_1");
    assert_eq!(body["quantity"], 4);
    assert_eq!(body["token"], "tok");
}
