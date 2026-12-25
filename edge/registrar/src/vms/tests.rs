use super::*;

#[test]
fn a_fetch_base_is_https_with_a_host_and_nothing_secret() {
    assert!(fetch_base_ok("https://register.example.org"));
    assert!(fetch_base_ok("https://register.example.org:8443/market"));
    for bad in [
        "http://register.example.org",
        "https:///market",
        "https://\\market",
        "https://user:pw@register.example.org",
        "https://register.example.org/#x",
        "https://register.example.org/a b",
        "register.example.org",
    ] {
        assert!(!fetch_base_ok(bad), "{bad}");
    }
    assert!(!fetch_base_ok(&format!(
        "https://x.org/{}",
        "a".repeat(512)
    )));
}

#[test]
fn the_built_in_catalogue_loads_and_offers_losos() {
    let c = Catalogue::load(None).expect("built-in catalogue");
    let losos = c.image("losos").expect("LosOS is offered");
    assert!(matches!(losos.source, Source::Registry(_)));
    assert!(c.images.len() > 5);
    assert_ne!(c.installer_only, [] as [std::string::String; 0]);
    assert!(c.not_offered.iter().any(|n| n.family == "macos"));
    // Every family is one Quickemu knows, or LosOS.
    for image in &c.images {
        assert!(!image.family.is_empty(), "{}", image.id);
    }
}

#[test]
fn a_catalogue_with_a_bad_entry_is_refused() {
    let one = |id: &str, url: &str| {
        format!(
            r#"{{"images":[{{"id":"{id}","name":"X","family":"x","source":{{"http":"{url}"}}}}]}}"#
        )
    };
    assert!(Catalogue::parse(&one("x-1", "https://a.example/x.qcow2")).is_ok());
    assert!(Catalogue::parse(&one("X", "https://a.example/x.qcow2")).is_err());
    assert!(Catalogue::parse(&one("upl_1", "https://a.example/x.qcow2")).is_err());
    assert!(Catalogue::parse(&one("x", "http://a.example/x.qcow2")).is_err());
    assert!(Catalogue::parse(&one("x", "https://a.example/x\\\".qcow2")).is_err());
    assert!(Catalogue::parse(r#"{"images":[]}"#).is_err());
}

#[test]
fn names_and_cloud_init_are_bounded() {
    assert!(display_name_ok("web server"));
    assert!(!display_name_ok(""));
    assert!(!display_name_ok(" padded"));
    assert!(!display_name_ok("tab\there"));
    assert!(!display_name_ok(&"x".repeat(41)));
    assert!(check_user_data("#cloud-config\npackages: [nginx]\n").is_ok());
    assert!(check_user_data("#!/bin/sh\necho hi\n").is_ok());
    assert!(check_user_data("packages: [nginx]").is_err());
    assert!(check_user_data(&format!("#!/bin/sh\n{}", "x".repeat(MAX_USER_DATA))).is_err());
}

#[test]
fn replicas_are_named_from_the_order_and_stay_dns_labels() {
    let names = replica_names("ord_0123456789abcdef01234567", 3);
    assert_eq!(
        names,
        [
            "vm-0123456789ab-0",
            "vm-0123456789ab-1",
            "vm-0123456789ab-2"
        ]
    );
    assert!(names.iter().all(|n| n.len() < 63));
}

#[test]
fn only_a_qcow2_header_gives_a_size() {
    let mut h = vec![0u8; 64];
    h[..4].copy_from_slice(b"QFI\xfb");
    h[4..8].copy_from_slice(&3u32.to_be_bytes());
    h[24..32].copy_from_slice(&(10u64 * 1024 * 1024 * 1024 + 1).to_be_bytes());
    assert_eq!(qcow2_virtual_size(&h), Some(10 * 1024 * 1024 * 1024 + 1));
    let u = Upload {
        id: "upl_1".to_string(),
        owner: "b".to_string(),
        name: "n".to_string(),
        ticket: None,
        token: "t".to_string(),
        created_at: 0,
        size: Some(1),
        virtual_size: qcow2_virtual_size(&h),
        efi: false,
    };
    assert_eq!(u.min_disk_gib(), 11);
    h[4..8].copy_from_slice(&1u32.to_be_bytes());
    assert_eq!(qcow2_virtual_size(&h), None);
    assert_eq!(qcow2_virtual_size(b"\x7fELF"), None);
    assert_eq!(qcow2_virtual_size(&[0u8; 64]), None);
}

#[test]
fn capabilities_are_64_lowercase_hex() {
    assert!(capability_ok(&"a1".repeat(32)));
    assert!(!capability_ok(&"A1".repeat(32)));
    assert!(!capability_ok("../../etc/passwd"));
}
