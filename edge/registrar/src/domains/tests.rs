use super::*;

mod claims;
mod lifecycle;
mod lookups;
mod wallet_records;
mod wallets;

/// The box the claims come from.
enum Machine {
    Uuid,
}

impl Machine {
    fn text(&self) -> &'static str {
        match self {
            Self::Uuid => "0b1c2d3e-4f50-4617-8899-aabbccddeeff",
        }
    }
}

fn opts() -> DomainsOpts {
    DomainsOpts {
        state_file: "/x/domains.json".to_string(),
        zone: "boxes.losos.cfd".to_string(),
        zone_file: "/x/zone".to_string(),
        nameservers: vec!["ns1.boxes.losos.cfd".to_string()],
        hostmaster: "hostmaster.boxes.losos.cfd".to_string(),
        ipv4: vec!["203.0.113.7".parse().unwrap()],
        ipv6: vec!["2001:db8::7".parse().unwrap()],
        doh_url: DEFAULT_DOH_URL.to_string(),
        public_domain: "losos.cfd".to_string(),
    }
}

fn vouched() -> Vouched {
    let uuid = Machine::Uuid.text();
    Vouched {
        box_uuid: uuid.to_string(),
        tenant: "a".to_string(),
    }
}

fn claim(domain: &str, tenant: &str) -> Claim {
    add(&DomainsState::default(), tenant, domain, 100)
        .unwrap()
        .claims
        .remove(0)
}

fn good(o: &DomainsOpts, domain: &str) -> Observed {
    let uuid = Machine::Uuid.text();
    Observed {
        txt: Ok(vec![challenge_token(domain, uuid, "a")]),
        addrs: Ok(vec![
            (5, format!("{}.", o.target_for(uuid))),
            (1, "203.0.113.7".to_string()),
        ]),
        wallet: None,
    }
}

#[test]
fn the_label_is_stable_short_and_not_the_uuid() {
    let uuid = Machine::Uuid.text();
    let l = box_label(uuid);
    assert_eq!(l.len(), 16);
    assert_eq!(l, box_label(uuid));
    assert!(!uuid.contains(&l));
    assert_ne!(l, box_label("0b1c2d3e-4f50-4617-8899-aabbccddeef0"));
    assert!(l.bytes().all(|b| b.is_ascii_hexdigit()));
}

#[test]
fn the_token_binds_domain_box_and_tenant() {
    let uuid = Machine::Uuid.text();
    let t = challenge_token("cloud.example.org", uuid, "tenant-1");
    assert!(t.starts_with(CHALLENGE_PREFIX));
    assert_eq!(t.len(), CHALLENGE_PREFIX.len() + 32);
    assert!(!t.contains("tenant-1"));
    assert_ne!(t, challenge_token("www.example.org", uuid, "tenant-1"));
    assert_ne!(t, challenge_token("cloud.example.org", uuid, "tenant-2"));
    assert_ne!(
        t,
        challenge_token(
            "cloud.example.org",
            "0b1c2d3e-4f50-4617-8899-aabbccddeef0",
            "tenant-1"
        )
    );
}

#[test]
fn domain_names_are_normalised_and_checked() {
    let o = opts();
    assert_eq!(
        Normal::normalize_domain(" Cloud.Example.ORG. ", &o).unwrap(),
        "cloud.example.org"
    );
    assert_eq!(
        Normal::normalize_domain("example.org", &o).unwrap(),
        "example.org"
    );
    assert_eq!(
        Normal::normalize_domain("xn--bcher-kva.example", &o).unwrap(),
        "xn--bcher-kva.example"
    );
    for bad in [
        "",
        "localhost",
        "büecher.example",
        "-a.example.org",
        "a-.example.org",
        "a..example.org",
        "a_b.example.org",
        "*.example.org",
        "10.0.0.1",
        "a.example.org/path",
        "mattbox.losos.cfd",
        "losos.cfd",
        "x.boxes.losos.cfd",
    ] {
        assert!(
            Normal::normalize_domain(bad, &o).is_err(),
            "{bad:?} was accepted"
        );
    }
    let long = format!("{}.org", "a".repeat(64));
    assert!(Normal::normalize_domain(&long, &o).is_err());
}
