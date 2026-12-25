//! An official edge's signed name.

use super::sample::Sample;
use super::support::trusted;
use crate::DomainCheck;
use losos_edge_path::Gateway;
use std::string::String;
use std::string::ToString;

fn code(g: Option<Gateway>) -> String {
    match g {
        Some(Gateway::Refused { code, .. }) => code,
        other => panic!("not refused: {other:?}"),
    }
}

#[test]
fn delv_reads_a_signed_ech_record() {
    let c = DomainCheck::parse(Sample::DelvEch.as_str());
    assert!(c.signed && c.ech && c.passed(), "{c:?}");
}

#[test]
fn delv_unsigned_or_failed_is_not_signed() {
    let unsigned = Sample::DelvEch
        .as_str()
        .replace("; fully validated", "; unsigned answer");
    assert_eq!(DomainCheck::parse(&unsigned), DomainCheck::default());
    assert_eq!(
        DomainCheck::parse(";; resolution failed: SERVFAIL\n"),
        DomainCheck::default()
    );
    assert_eq!(DomainCheck::parse(""), DomainCheck::default());
}

#[test]
fn delv_signed_without_ech_is_not_enough() {
    let no_record = "; negative response, fully validated\n\
        ; mattbox.boxes.example.test. 300 IN \\-HTTPS ;-$NXRRSET\n";
    let c = DomainCheck::parse(no_record);
    assert!(c.signed && !c.ech, "{c:?}");
    // An HTTPS record without a key, signed.
    let plain = Sample::DelvEch
        .as_str()
        .replace(" ech=\"AEX+DQBBAQAgACA=\"", "");
    let c = DomainCheck::parse(&plain);
    assert!(c.signed && !c.ech, "{c:?}");
    // `ech=` in an RRSIG's or a comment's text is not a record.
    let rrsig_only = "; fully validated\nx.test. 300 IN RRSIG HTTPS 13 2 300 1 2 3 x.test. ech=\n";
    assert!(!DomainCheck::parse(rrsig_only).ech);
}

#[test]
fn the_domain_is_the_https_urls_host() {
    assert_eq!(
        DomainCheck::name_of("https://Register.Example.Test:8443/x").as_deref(),
        Some("register.example.test")
    );
    assert_eq!(
        DomainCheck::name_of("https://register.example.test.").as_deref(),
        Some("register.example.test")
    );
    for url in [
        "http://register.example.test",
        "https://192.0.2.1",
        "https://[2001:db8::1]:443",
        "https://localhost",
        "https://-bad.example.test",
        "https://a_b.example.test",
    ] {
        assert_eq!(DomainCheck::name_of(url), None, "{url}");
    }
}

#[test]
fn a_trusted_gateway_keeps_its_trust_only_at_a_signed_ech_name() {
    let pass = DomainCheck {
        signed: true,
        ech: true,
    };
    let url = "https://register.example.test";
    let mut asked = None;
    let held = DomainCheck::hold(url, Some(trusted()), |n| {
        asked = Some(n.to_string());
        pass
    });
    assert_eq!(held, Some(trusted()));
    assert_eq!(asked.as_deref(), Some("register.example.test"));

    let unsigned = DomainCheck::hold(url, Some(trusted()), |_| DomainCheck::default());
    assert_eq!(code(unsigned), "domainUnsigned");
    let no_ech = DomainCheck::hold(url, Some(trusted()), |_| DomainCheck {
        signed: true,
        ech: false,
    });
    assert_eq!(code(no_ech), "domainNoEch");
    let plain = DomainCheck::hold("http://register.example.test", Some(trusted()), |_| pass);
    assert_eq!(code(plain), "domainNotHttps");
}

#[test]
fn only_a_trusted_gateway_is_looked_up() {
    let refused = Some(Gateway::Refused {
        code: "unknownImage".into(),
        reason: "r".into(),
    });
    for g in [None, refused] {
        let out = DomainCheck::hold("https://register.example.test", g.clone(), |_| {
            panic!("looked up")
        });
        assert_eq!(out, g);
    }
}
