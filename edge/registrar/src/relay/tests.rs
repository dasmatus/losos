use super::*;

#[test]
fn an_uplink_file_from_before_the_quic_tunnel_still_reads() {
    let old = r#"{"registrar_url":"https://register.losos.cfd",
        "rathole_endpoint":"edge.losos.cfd:2333","id":"acme",
        "token_file":"/var/lib/losos-edge/uplink.token",
        "noise_public_key_file":"/var/lib/losos-edge/hub-noise.pub"}"#;
    let f: UplinkFile = serde_json::from_str(old).unwrap();
    assert_eq!(f.tunnel_endpoint, "edge.losos.cfd:2333");
    assert_eq!(f.pin_file, "/var/secrets/losos-uplink-tunnel-pin");
}

#[test]
fn labels_and_names() {
    assert!(dns_label("mattbox"));
    assert!(dns_label("box-01"));
    assert!(!dns_label("MattBox"));
    assert!(!dns_label("a.b"));
    assert!(!dns_label("-a"));
    assert!(!dns_label(""));
    assert!(dns_name("mattbox.acme.losos.cfd"));
    assert!(!dns_name("mattbox..acme"));
}

#[test]
fn one_label_under_the_zone_and_no_more() {
    assert!(hostname_in_zone("mattbox.acme.losos.cfd", "acme.losos.cfd"));
    assert!(hostname_in_zone(
        "mattbox.acme.losos.cfd",
        "acme.losos.cfd."
    ));
    assert!(!hostname_in_zone("acme.losos.cfd", "acme.losos.cfd"));
    assert!(!hostname_in_zone("a.b.acme.losos.cfd", "acme.losos.cfd"));
    assert!(!hostname_in_zone("mattboxacme.losos.cfd", "acme.losos.cfd"));
    assert!(!hostname_in_zone(
        "mattbox.other.losos.cfd",
        "acme.losos.cfd"
    ));
    assert!(!hostname_in_zone("mattbox.acme.losos.cfd", ""));
}

#[test]
fn refusals_name_the_rule() {
    let ok = RelayTenant {
        id: "mattbox".into(),
        hostname: "mattbox.acme.losos.cfd".into(),
        pass: None,
        tls: None,
    };
    assert_eq!(refusal(&ok, "acme.losos.cfd", false), None);
    assert!(refusal(&ok, "acme.losos.cfd", true)
        .unwrap()
        .contains("direct tenant"));
    let bad_id = RelayTenant {
        id: "Matt.Box".into(),
        ..ok.clone()
    };
    assert!(refusal(&bad_id, "acme.losos.cfd", false)
        .unwrap()
        .contains("DNS label"));
    let bad_host = RelayTenant {
        hostname: "mattbox.losos.cfd".into(),
        ..ok
    };
    assert!(refusal(&bad_host, "acme.losos.cfd", false)
        .unwrap()
        .contains("relay zone"));
}

#[tokio::test]
async fn enrolment_is_first_come_and_forgettable() {
    let dir = std::env::temp_dir().join(format!(
        "losos-enrol-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos())
    ));
    let e = Enrolment::new(&dir);
    assert_eq!(
        e.list().await.unwrap(),
        [] as [(std::string::String, std::string::String); 0]
    );
    assert!(e
        .enrol("mattbox", "mattbox.acme.losos.cfd", "t0ken")
        .await
        .unwrap());
    assert!(!e.enrol("mattbox", "other", "another").await.unwrap());
    let token = std::fs::read_to_string(dir.join("mattbox.token")).unwrap();
    assert_eq!(token.trim(), "t0ken");
    assert!(e.rehost("mattbox", "mb.acme.losos.cfd").await.unwrap());
    assert!(!e.rehost("mattbox", "mb.acme.losos.cfd").await.unwrap());
    assert_eq!(
        e.list().await.unwrap(),
        vec![("mattbox".to_string(), "mb.acme.losos.cfd".to_string())]
    );
    assert!(e.owns(&dir.join("mattbox.token")));
    assert!(e.forget("mattbox").await.unwrap());
    assert!(!e.forget("mattbox").await.unwrap());
    assert!(!dir.join("mattbox.token").exists());
    let _ = std::fs::remove_dir_all(&dir);
}
