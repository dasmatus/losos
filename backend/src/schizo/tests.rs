use super::*;

fn store() -> (tempfile::TempDir, Schizo) {
    let dir = tempfile::tempdir().unwrap();
    let s = Schizo::new(dir.path().join("schizo.json"));
    (dir, s)
}

fn code(s: &str) -> Secret {
    Secret::new(s)
}

fn check_in(s: &Schizo, id: &str, now: u64) -> Policy {
    s.policy(id, id, None, None, now).unwrap()
}

#[test]
fn off_by_default_and_nothing_to_hand_out() {
    let (_d, s) = store();
    assert!(!s.on());
    let p = check_in(&s, "a", 2);
    assert_eq!((p.on, p.full, p.duress, p.wipe), (false, false, None, None));
}

#[test]
fn an_unreadable_file_closes_the_market() {
    let (d, s) = store();
    std::fs::write(d.path().join("schizo.json"), "not json").unwrap();
    assert!(s.on());
}

#[test]
fn the_full_form_needs_a_code_that_is_not_the_password() {
    let (_d, s) = store();
    let err = s.set(true, true, None, |_| false, 1).unwrap_err();
    assert_eq!(err.downcast_ref(), Some(&Refused::DuressMissing));
    let err = s
        .set(true, true, Some(&code("12345")), |_| false, 1)
        .unwrap_err();
    assert_eq!(err.downcast_ref(), Some(&Refused::DuressLength));
    let err = s
        .set(
            true,
            true,
            Some(&code("hunter22")),
            |c| c.expose() == "hunter22",
            1,
        )
        .unwrap_err();
    assert_eq!(err.downcast_ref(), Some(&Refused::DuressIsPassword));
    assert!(!s.on(), "nothing changed");
    s.set(true, true, Some(&code("482916")), |_| false, 5)
        .unwrap();
    assert!(s.on());
}

#[test]
fn every_computer_hears_of_it_and_off_takes_the_code_back() {
    let (_d, s) = store();
    s.set(true, true, Some(&code("482916")), |_| false, 5)
        .unwrap();
    for id in ["a", "b"] {
        let p = check_in(&s, id, 6);
        assert!(p.on && p.full);
        let hash = p.duress.expect("the hash, while full");
        assert!(crate::people::verify_password(&hash, &code("482916")));
    }
    s.set(true, false, None, |_| false, 7).unwrap();
    let p = check_in(&s, "a", 8);
    assert!(p.on && !p.full && p.duress.is_none());
    s.set(false, true, Some(&code("482916")), |_| false, 9)
        .unwrap();
    let p = check_in(&s, "a", 10);
    assert!(
        !p.on && !p.full && p.duress.is_none(),
        "off is off, code or not"
    );
}

#[test]
fn a_wrong_code_does_nothing() {
    let (_d, s) = store();
    s.set(true, true, Some(&code("482916")), |_| false, 5)
        .unwrap();
    check_in(&s, "a", 5);
    assert_eq!(s.report("a", &code("000000"), 6).unwrap(), Reported::Wrong);
    assert_eq!(check_in(&s, "a", 7).wipe, None);
}

#[test]
fn without_the_full_form_the_code_starts_nothing() {
    let (_d, s) = store();
    s.set(true, true, Some(&code("482916")), |_| false, 5)
        .unwrap();
    s.set(true, false, None, |_| false, 6).unwrap();
    assert_eq!(s.report("a", &code("482916"), 7).unwrap(), Reported::Wrong);
}

#[test]
fn the_order_waits_for_every_other_computer_until_it_confirms() {
    let (_d, s) = store();
    s.set(true, true, Some(&code("482916")), |_| false, 5)
        .unwrap();
    for id in ["a", "b", "c"] {
        check_in(&s, id, 5);
    }
    assert_eq!(s.report("a", &code("482916"), 6).unwrap(), Reported::Wipe);
    assert_eq!(
        s.report("b", &code("482916"), 6).unwrap(),
        Reported::Already
    );
    // a typed it and b reported it too: both are wiping already.
    assert_eq!(check_in(&s, "a", 7).wipe, None);
    assert_eq!(check_in(&s, "b", 7).wipe, None);
    // c was off. Days later it checks in and hears of it.
    let order = check_in(&s, "c", 900_000).wipe.expect("the order waited");
    assert_eq!(s.waiting().unwrap(), vec!["c".to_string()]);
    assert!(
        !s.ack("c", "wipe_other", 900_001).unwrap(),
        "only this order"
    );
    assert!(s.ack("c", &order, 900_001).unwrap());
    assert_eq!(check_in(&s, "c", 900_002).wipe, None);
    assert_eq!(s.waiting().unwrap(), [] as [std::string::String; 0]);
    // d joined later and never confirmed: it hears of it too.
    assert!(check_in(&s, "d", 900_003).wipe.is_some());
}

#[test]
fn onion_addresses_go_round_while_it_is_on() {
    let (_d, s) = store();
    let onion_a = format!("{}.onion", "a".repeat(56));
    let onion_box = format!("{}.onion", "b".repeat(56));
    let p = s
        .policy("a", "a", Some(&onion_a), Some(&onion_box), 2)
        .unwrap();
    assert_eq!(p.peers, [] as [crate::schizo::Peer; 0]);
    s.set(true, false, None, |_| false, 3).unwrap();
    let p = s
        .policy("b", "b", Some("not an onion"), Some(&onion_box), 4)
        .unwrap();
    let peers: Vec<_> = p
        .peers
        .iter()
        .map(|p| (p.id.as_str(), p.onion.as_str()))
        .collect();
    assert_eq!(
        peers,
        [("box", onion_box.as_str()), ("a", onion_a.as_str())]
    );
    let p = check_in(&s, "a", 5);
    assert!(
        p.peers.is_empty(),
        "b gave no address, and the box none this time"
    );
}

#[test]
fn tor_goes_into_the_overrides_once() {
    let body = "{ ... }:\n{\n  losos.hostName = \"box\";\n}\n";
    let with = with_tor(body).unwrap();
    assert_eq!(
        with,
        "{ ... }:\n{\n  losos.hostName = \"box\";\n  losos.hidden.tor.enable = true;\n}\n"
    );
    assert_eq!(with_tor(&with), None);
    let off = with.replace("= true", "= false");
    assert_eq!(with_tor(&off).unwrap(), with);
}

#[test]
fn onions() {
    assert!(valid_onion(&format!("{}.onion", "a2".repeat(28))));
    assert!(!valid_onion(&format!("{}.onion", "A".repeat(56))));
    assert!(!valid_onion("short.onion"));
}

#[test]
fn market_routes() {
    for p in [
        "/api/market",
        "/api/market/orders",
        "/api/vms",
        "/api/vms/images",
    ] {
        assert!(market_route(p), "{p}");
    }
    for p in ["/api/marketing", "/api/vmsx", "/api/machines", "/api/me"] {
        assert!(!market_route(p), "{p}");
    }
}
