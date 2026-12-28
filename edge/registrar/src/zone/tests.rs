use super::*;

fn opts() -> DomainsOpts {
    DomainsOpts::build()
        .state_file(String::new())
        .zone("boxes.losos.cfd".to_string())
        .zone_file(String::new())
        .nameservers(vec![
            "ns1.boxes.losos.cfd".to_string(),
            "ns.other.example".to_string(),
        ])
        .hostmaster("hostmaster.boxes.losos.cfd".to_string())
        .ipv4(vec!["203.0.113.7".parse().unwrap()])
        .ipv6(vec!["2001:db8::7".parse().unwrap()])
        .doh_url(String::new())
        .public_domain("losos.cfd".to_string())
        .done()
}

#[test]
fn the_zone_carries_soa_ns_glue_and_one_name_per_box() {
    let mut names = ZoneNames::default();
    assert!(names.add_fqdn("3f9a1c0e7b2d4a55.boxes.losos.cfd", "boxes.losos.cfd"));
    assert!(names.add_fqdn("Mattbox.Boxes.losos.cfd.", "boxes.losos.cfd"));
    assert!(!names.add_fqdn("mattbox.losos.cfd", "boxes.losos.cfd"));
    assert!(!names.add_fqdn("boxes.losos.cfd", "boxes.losos.cfd"));
    assert!(!names.add_fqdn("evil;x.boxes.losos.cfd", "boxes.losos.cfd"));
    let z = render(&opts(), &names, 1_700_000_000);
    assert_eq!(
        z,
        "; Written by losos-registrar. Do not edit: the next reconcile replaces it.\n\
             $ORIGIN boxes.losos.cfd.\n\
             $TTL 300\n\
             @ IN SOA ns1.boxes.losos.cfd. hostmaster.boxes.losos.cfd. 1700000000 3600 600 1209600 300\n\
             @ IN NS ns1.boxes.losos.cfd.\n\
             @ IN NS ns.other.example.\n\
             @ IN A 203.0.113.7\n\
             @ IN AAAA 2001:db8::7\n\
             3f9a1c0e7b2d4a55 IN A 203.0.113.7\n\
             3f9a1c0e7b2d4a55 IN AAAA 2001:db8::7\n\
             mattbox IN A 203.0.113.7\n\
             mattbox IN AAAA 2001:db8::7\n\
             ns1 IN A 203.0.113.7\n\
             ns1 IN AAAA 2001:db8::7\n"
    );
    assert_eq!(serial_of(&z), Some(1_700_000_000));
}

#[test]
fn a_bound_wallet_is_a_txt_record_at_the_name() {
    let address = "0x5aaeb6053f3e94c9b9a09f33669435e7ef1beaed";
    let record = crate::domains::ens_record(address);
    assert_eq!(
        record,
        "ENS1 dnsname.ens.eth 0x5aaeb6053f3e94c9b9a09f33669435e7ef1beaed"
    );
    assert!(record.len() <= 255, "{}", record.len());
    let mut names = ZoneNames::default();
    assert!(names.add_txt("Mattbox.boxes.losos.cfd.", "boxes.losos.cfd", &record));
    assert!(!names.add_txt("mattbox.losos.cfd", "boxes.losos.cfd", &record));
    assert!(!names.add_txt("x.boxes.losos.cfd", "boxes.losos.cfd", &"a".repeat(256)));
    assert!(!names.add_txt("x.boxes.losos.cfd", "boxes.losos.cfd", "line\nbreak"));
    assert!(names.add_txt("q.boxes.losos.cfd", "boxes.losos.cfd", "say \"hi\" \\o/"));
    let z = render(&opts(), &names, 1);
    assert!(
        z.contains(&format!("\nmattbox IN A 203.0.113.7\nmattbox IN AAAA 2001:db8::7\nmattbox IN TXT \"{record}\"\n")),
        "{z}"
    );
    assert!(z.contains("q IN TXT \"say \\\"hi\\\" \\\\o/\"\n"), "{z}");
    assert!(!z.contains("\nx IN"), "{z}");
}

#[test]
fn an_ech_key_puts_an_https_record_at_every_name() {
    let mut names = ZoneNames::default();
    names.add_fqdn("mattbox.boxes.losos.cfd", "boxes.losos.cfd");
    names.ech = Some("AEX+DQBBAQAgACA=".to_string());
    let z = render(&opts(), &names, 1);
    let https = "IN HTTPS 1 . alpn=\"h3,h2\" ech=\"AEX+DQBBAQAgACA=\"\n";
    assert!(z.contains(&format!("\n@ {https}")), "{z}");
    assert!(z.contains(&format!("\nmattbox {https}")), "{z}");
    // Anything that is not base64 is left out rather than quoted.
    names.ech = Some("x\" IN TXT \"y".to_string());
    assert!(!render(&opts(), &names, 1).contains("HTTPS"));
    names.ech = None;
    assert!(!render(&opts(), &names, 1).contains("HTTPS"));
}

#[test]
fn a_box_that_ends_tls_itself_gets_no_https_record() {
    let mut names = ZoneNames::default();
    names.add_fqdn("mattbox.boxes.losos.cfd", "boxes.losos.cfd");
    names.add_fqdn("other.boxes.losos.cfd", "boxes.losos.cfd");
    names.skip_https("mattbox.boxes.losos.cfd", "boxes.losos.cfd");
    names.ech = Some("AEX+DQBBAQAgACA=".to_string());
    let z = render(&opts(), &names, 1);
    assert!(z.contains("\nother IN HTTPS "), "{z}");
    assert!(z.contains("\n@ IN HTTPS "), "{z}");
    assert!(!z.contains("\nmattbox IN HTTPS"), "{z}");
    // Its address records stay: the name still resolves to the edge.
    assert!(z.contains("\nmattbox IN A "), "{z}");
}

#[test]
fn an_unchanged_zone_is_not_rewritten_and_a_changed_one_gets_a_larger_serial() {
    let o = opts();
    let mut names = ZoneNames::default();
    names.add_fqdn("a.boxes.losos.cfd", o.zone());
    let first = next_zone(&o, &names, None, 1000).unwrap();
    assert_eq!(serial_of(&first), Some(1000));
    assert_eq!(next_zone(&o, &names, Some(&first), 5000), None);
    names.add_fqdn("b.boxes.losos.cfd", o.zone());
    // Clock behind the old serial (two changes in one second, or a clock
    // step back): still strictly larger.
    let second = next_zone(&o, &names, Some(&first), 900).unwrap();
    assert_eq!(serial_of(&second), Some(1001));
    let third = next_zone(&o, &ZoneNames::default(), Some(&second), 7000).unwrap();
    assert_eq!(serial_of(&third), Some(7000));
    // A hand-edited file with no readable serial is replaced.
    assert!(next_zone(&o, &names, Some("garbage"), 10).is_some());
    assert_eq!(next_serial(Some(u32::MAX), 5), u32::MAX);
}
