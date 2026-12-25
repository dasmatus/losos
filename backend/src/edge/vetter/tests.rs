//! What the box does around the checks, which are losos-access's own.

use super::*;
use crate::edge::{assemble_with, Advert, Source};
use rand::{random, rng};

/// A wire that answers what it is told and counts the hellos.
struct FakeWire {
    hello: Result<Option<String>, String>,
    asked: std::cell::Cell<u32>,
}

impl FakeWire {
    fn new(hello: Result<Option<String>, String>) -> Self {
        FakeWire {
            hello,
            asked: std::cell::Cell::new(0),
        }
    }
}

impl Wire for FakeWire {
    fn hello(&self, _url: &str, _nonce: &str) -> Result<Option<String>, String> {
        self.asked.set(self.asked.get() + 1);
        self.hello.clone()
    }
    fn attest(&self, _url: &str, _body: &str, _tls_key: &str) -> Result<String, String> {
        Err("not asked in these tests".into())
    }
}

fn gateway_url() -> &'static str {
    "http://gw.local:8443"
}

/// The gateway at [`gateway_url`], as the LAN browse reads its advert.
fn gateway() -> Advert {
    Advert::build()
        .name("gateway".into())
        .host("gw.local".into())
        .address("192.168.1.2".into())
        .port(8443)
        .url(Some(gateway_url().into()))
        .tunnel(Some("gw.local:2333".into()))
        .done()
}

fn disabled_entry() -> DisabledGateway {
    DisabledGateway::build()
        .url(gateway_url().into())
        .ek_id("000b".to_string() + "aa".repeat(32).as_str())
        .fingerprint("ABCDEF0123456789ABCDEF0123456789ABCDEF01".into())
        .code("tainted".into())
        .reason("the gateway's settings or state changed after it booted (PCR 15)".into())
        .since(1_900_000_000)
        .done()
}

#[test]
fn a_box_with_no_anchors_asks_no_edge_anything() {
    let wire = FakeWire::new(Ok(Some("{}".into())));
    let mut v = Vetter::new(None, Ledger::default());
    let answer = v.vet(
        gateway_url(),
        &wire,
        &random::<u64>().to_string(),
        1,
        &mut rng(),
    );
    assert_eq!(answer, (None, false));
    assert_eq!(wire.asked.get(), 0);
}

#[test]
fn an_edge_with_no_passport_or_out_of_reach_is_not_judged() {
    let mut v = Vetter::new(Some(Anchors::default()), Ledger::default());
    for answer in [Ok(None), Err("timed out".to_string())] {
        let wire = FakeWire::new(answer);
        let answer = v.vet(
            gateway_url(),
            &wire,
            &random::<u64>().to_string(),
            1,
            &mut rng(),
        );
        assert_eq!(answer, (None, false));
        assert_eq!(wire.asked.get(), 1);
    }
}

#[test]
fn a_passport_that_does_not_hold_is_refused_and_asked_again() {
    let wire = FakeWire::new(Ok(Some("{\"settings\":1}".into())));
    let mut v = Vetter::new(Some(Anchors::default()), Ledger::default());
    for round in 1..=2 {
        let (g, changed) = v.vet(
            gateway_url(),
            &wire,
            &random::<u64>().to_string(),
            round,
            &mut rng(),
        );
        assert!(!changed);
        match g {
            Some(Gateway::Refused { code, .. }) => assert_eq!(code, "malformed"),
            other => panic!("{other:?}"),
        }
        assert_eq!(wire.asked.get(), u32::try_from(round).unwrap());
    }
    assert_eq!(*v.ledger.disabled(), [] as [DisabledGateway; 0]);
}

#[test]
fn a_disabled_gateway_is_not_asked_and_is_never_the_path() {
    let wire = FakeWire::new(Ok(Some("{}".into())));
    let ledger = Ledger::new(vec![disabled_entry()]);
    let mut v = Vetter::new(Some(Anchors::default()), ledger.clone());
    let (g, changed) = v.vet(
        gateway_url(),
        &wire,
        &random::<u64>().to_string(),
        5,
        &mut rng(),
    );
    assert!(!changed);
    assert_eq!(wire.asked.get(), 0);
    assert!(matches!(g, Some(Gateway::Disabled { ref code, .. }) if code == "tainted"));

    // The same TPM or owner key behind another URL is the same gateway.
    let e = disabled_entry();
    assert!(ledger
        .find("http://moved.local:8443", Some(e.ek_id()), None)
        .is_some());
    assert!(ledger
        .find(
            "http://moved.local:8443",
            None,
            Some(&e.fingerprint().to_lowercase())
        )
        .is_some());
    assert!(ledger
        .find("http://other.local:8443", Some("000b00"), Some("00"))
        .is_none());

    // The scan shows it, never tunnels through it, and falls back to the
    // configured edge.
    let status = assemble_with(
        Some(&[gateway()]),
        Some("https://losos-edge.example"),
        Some("edge.losos.cfd:2333"),
        |_| true,
        |_| None,
        |url| (url == gateway_url()).then(|| Gateway::from(&disabled_entry())),
        9,
    );
    assert!(status.edges()[0].disabled());
    assert!(!status.official());
    assert_eq!(
        status.path().as_ref().expect("a path").source(),
        Source::Configured
    );
    let doc = status.to_json();
    assert_eq!(doc["edges"][0]["gateway"]["state"], "disabled");
    assert_eq!(doc["edges"][0]["gateway"]["code"], "tainted");
    assert!(doc["edges"][1].get("gateway").is_none());
}
