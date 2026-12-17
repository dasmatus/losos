use super::*;

#[test]
fn a_trusted_gateway_keeps_its_trust_only_at_a_signed_ech_name() {
    let pass = DomainCheck {
        signed: true,
        ech: true,
    };
    let url = "https://register.example.test";
    let mut asked = None;
    let held = hold_to_domain(url, Some(trusted()), |n| {
        asked = Some(n.to_string());
        pass
    });
    assert_eq!(held, Some(trusted()));
    assert_eq!(asked.as_deref(), Some("register.example.test"));

    let unsigned = hold_to_domain(url, Some(trusted()), |_| DomainCheck::default());
    assert_eq!(code(unsigned), "domainUnsigned");
    let no_ech = hold_to_domain(url, Some(trusted()), |_| DomainCheck {
        signed: true,
        ech: false,
    });
    assert_eq!(code(no_ech), "domainNoEch");
    let plain = hold_to_domain("http://register.example.test", Some(trusted()), |_| pass);
    assert_eq!(code(plain), "domainNotHttps");
}

#[test]
fn only_a_trusted_gateway_is_looked_up() {
    let refused = Some(Gateway::Refused {
        code: "unknownImage".into(),
        reason: "r".into(),
    });
    for g in [None, refused] {
        let out = hold_to_domain("https://register.example.test", g.clone(), |_| {
            panic!("looked up")
        });
        assert_eq!(out, g);
    }
}
