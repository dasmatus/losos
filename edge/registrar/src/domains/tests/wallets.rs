use super::*;

/// A wallet's key, its address and its signature of the binding.
fn wallet(tenant: &str) -> (String, String) {
    let secret = [7u8; 32];
    let key = k256::ecdsa::SigningKey::from_bytes((&secret).into()).unwrap();
    let address = crate::stablecoin::address_of(key.verifying_key());
    let message = wallet_message("boxes.losos.cfd", tenant, &address);
    let signature = crate::stablecoin::testing::sign_personal(&secret, message.as_bytes());
    (address, signature)
}

#[test]
fn a_wallet_binds_only_with_its_own_signature_for_this_box_and_edge() {
    let o = opts();
    let (address, signature) = wallet("mattbox");
    let s = bind_wallet(
        &DomainsState::default(),
        &o,
        "mattbox",
        &address.to_uppercase().replace("0X", "0x"),
        &signature,
        5,
    )
    .unwrap();
    let w = &s.wallets["mattbox"];
    assert_eq!(w.address, address);
    assert_eq!(w.bound_at, 5);
    // Binding the same address again keeps the first time.
    let again = bind_wallet(&s, &o, "mattbox", &address, &signature, 9).unwrap();
    assert_eq!(again.wallets["mattbox"].bound_at, 5);

    // The same signature binds no other box, and no other edge's zone.
    assert!(matches!(
        bind_wallet(
            &DomainsState::default(),
            &o,
            "otherbox",
            &address,
            &signature,
            5
        ),
        Err(DomainError::Invalid(_))
    ));
    let elsewhere = DomainsOpts {
        zone: "boxes.other.example".to_string(),
        ..opts()
    };
    assert!(bind_wallet(
        &DomainsState::default(),
        &elsewhere,
        "mattbox",
        &address,
        &signature,
        5
    )
    .is_err());
    // Nor another address, nor garbage.
    assert!(bind_wallet(
        &DomainsState::default(),
        &o,
        "mattbox",
        "0x1111111111111111111111111111111111111111",
        &signature,
        5
    )
    .is_err());
    assert!(bind_wallet(
        &DomainsState::default(),
        &o,
        "mattbox",
        "mattbox.eth",
        &signature,
        5
    )
    .is_err());
    assert!(bind_wallet(&DomainsState::default(), &o, "mattbox", &address, "0x00", 5).is_err());

    let gone = unbind_wallet(&s, "mattbox");
    assert!(gone.wallets.is_empty());
    assert_eq!(unbind_wallet(&gone, "mattbox"), gone);
}

#[test]
fn the_view_names_the_box_and_its_wallet() {
    let uuid = Machine::Uuid.text();
    let o = opts();
    let (address, signature) = wallet("mattbox");
    let s = DomainsState::default();
    let v = view(&s, "mattbox", Some("Mattbox.boxes.losos.cfd"), None, &o);
    assert_eq!(v.box_id, "mattbox");
    assert_eq!(v.zone, "boxes.losos.cfd");
    assert_eq!(v.names, vec!["mattbox.boxes.losos.cfd".to_string()]);
    assert_eq!(v.wallet, None);
    // A hostname outside the zone is not the edge's to sign for; the
    // label joins once buyers can pay it.
    let v = view(
        &s,
        "mattbox",
        Some("mattbox.losos.cfd"),
        Some(&vouched()),
        &o,
    );
    assert_eq!(v.names, vec![o.target_for(uuid)]);

    let s = bind_wallet(&s, &o, "mattbox", &address, &signature, 5).unwrap();
    let s = add(&s, "mattbox", "cloud.example.org", 6).unwrap();
    let v = view(&s, "mattbox", None, None, &o);
    let w = v.wallet.unwrap();
    assert_eq!(w.address, address);
    assert_eq!(w.record, ens_record(&address));
    let json = serde_json::to_value(view(&s, "mattbox", None, None, &o)).unwrap();
    assert_eq!(json["box"], "mattbox");
    assert!(json.get("box_id").is_none());
    // Another box sees none of it.
    assert_eq!(view(&s, "otherbox", None, None, &o).wallet, None);
    // Removed tenants lose their wallet with their claims.
    let mut pruned = s.clone();
    assert!(prune(&mut pruned, |t| t != "mattbox", 7));
    assert!(pruned.wallets.is_empty() && pruned.claims.is_empty());
}
