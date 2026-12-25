use super::*;

#[test]
fn retired_lines_are_dropped_and_nothing_else() {
    let old = "{ ... }:\n{\n  losos.keyring.enable = true;\n  losos.hostName = \"box2\";\n  losos.aio.apachePort = 1;\n  losos.aio.https = false; losos.gpu.enable = false;\n  # losos.keyring.enable is gone\n}\n";
    let new = drop_retired(old);
    assert_eq!(
        new,
        "{ ... }:\n{\n  losos.hostName = \"box2\";\n  losos.aio.https = false; losos.gpu.enable = false;\n  # losos.keyring.enable is gone\n}\n"
    );
    assert!(is_retired("aio.apachePort"));
    assert!(is_retired("tag.opencodeBin") && is_retired("hardening.apparmor"));
    assert!(is_retired("tag.spilloverStart"));
    assert!(!["cloud.trashDays", "hardening.nosmt", "tag.model"]
        .into_iter()
        .any(is_retired));
    assert!(is_retired("edge.gateway.skypilot.port"));
    assert_eq!(drop_retired(DEFAULT_OVERRIDES_NIX), DEFAULT_OVERRIDES_NIX);
}

#[test]
fn rathole_settings_are_retired_and_the_tunnel_ones_are_not() {
    let old = "{\n  losos.proxy.bootstrapTokenFile = \"/var/secrets/b\";\n  losos.proxy.noisePublicKeyFile = \"/var/secrets/n.pub\";\n  losos.edgeGateway.tunnelPinFile = \"/var/secrets/p\";\n}\n";
    assert_eq!(
        drop_retired(old),
        "{\n  losos.edgeGateway.tunnelPinFile = \"/var/secrets/p\";\n}\n"
    );
    assert!(is_retired("proxy.rathole.package"));
    assert!(!is_retired("proxy.edgeTunnelEndpoint"));
    assert!(!is_retired("edgeGateway.tunnelEndpoint"));
}

#[test]
fn inject_bool_patches_its_own_key_only() {
    let lines: Vec<String> = vec![
        "{".into(),
        "  losos.sharingMyStorage = true;".into(),
        "  losos.sharingLocally = false;".into(),
        "}".into(),
    ];
    let out = inject_bool("sharingLocally", true, &lines);
    assert_eq!(out[1], "  losos.sharingMyStorage = true;");
    assert_eq!(out[2], "  losos.sharingLocally = true;");
    let none: Vec<String> = vec![
        "{".into(),
        "  losos.sharingMyStorage = true;".into(),
        "}".into(),
    ];
    let out = inject_bool("sharingLocally", true, &none);
    assert_eq!(out[2], "  losos.sharingLocally = true;");
    assert_eq!(out[3], "}");
    assert!(parse_settings(&out.join("\n")).sharing_locally.on());
}

#[test]
fn inject_replaces_an_existing_assignment_in_place() {
    let lines: Vec<String> = vec![
        "{".into(),
        "  losos.sharingMyStorage = true;".into(),
        "}".into(),
    ];
    let out = inject_line(false, &lines);
    assert_eq!(out[1], "  losos.sharingMyStorage = false;");
    assert_eq!(out.len(), 3);
}

#[test]
fn inject_inserts_before_the_closing_brace_when_absent() {
    let lines: Vec<String> = vec!["{".into(), "  losos.hostName = \"x\";".into(), "}".into()];
    let out = inject_line(true, &lines);
    assert_eq!(out[2], "  losos.sharingMyStorage = true;");
    assert_eq!(out[3], "}");
}

#[test]
fn inject_ignores_a_comment_that_only_mentions_the_option() {
    let lines: Vec<String> = vec![
        "{".into(),
        "  # losos.sharingMyStorage is set by the admin UI".into(),
        "}".into(),
    ];
    let out = inject_line(true, &lines);
    // the comment survives untouched; the assignment is inserted separately
    assert!(out[1].starts_with("  #"));
    assert_eq!(out[2], "  losos.sharingMyStorage = true;");
}
