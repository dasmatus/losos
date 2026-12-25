use super::*;
#[cfg(test)]
mod describe_changes;

mod applying;
mod editing;

#[test]
fn hash_inside_a_string_is_part_of_the_value() {
    let line = r#"  losos.upgradeFlakeUri = "git+file:///etc/nixos#install"; # the default"#;
    assert_eq!(
        parse_line(line),
        Some((
            "upgradeFlakeUri".to_string(),
            r#""git+file:///etc/nixos#install""#.to_string()
        ))
    );
    assert_eq!(
        parse_line(r##"  losos.hostName = "a\"#b"; # c"##),
        Some(("hostName".to_string(), r##""a\"#b""##.to_string()))
    );
    assert_eq!(
        parse_line("  losos.x = true; # a # b"),
        Some(("x".to_string(), "true".to_string()))
    );
}

#[test]
fn parses_the_committed_default_body() {
    let s = parse_settings(DEFAULT_OVERRIDES_NIX);
    assert_eq!(s, Settings::default());
}

/// The constant and the real `modules/overrides.nix` must agree, or
/// `factory-reset` changes settings it was never asked to. Parses are
/// compared, not bytes: the headers and comments differ on purpose.
/// `include_str!` leaves this crate, so a build with `doCheck` on needs
/// a wider `src` in `nix/packages.nix`.
#[test]
fn the_committed_module_and_the_constant_agree() {
    let module = include_str!("../../../modules/overrides.nix");
    assert_eq!(
        parse_settings(module),
        parse_settings(DEFAULT_OVERRIDES_NIX),
        "modules/overrides.nix and DEFAULT_OVERRIDES_NIX have drifted; \
             factory-reset would silently change settings"
    );
}

/// The keys are spelled right and reach the fields. Every default is
/// `false`, and so is a key that never matches, so only flipping all
/// three to `true` tells a working lookup from one that falls through.
#[test]
fn hardening_flags_are_read_from_the_file() {
    let body = "{ ... }:\n{\n  \
             losos.hardening.malloc = true;\n  \
             losos.hardening.nosmt = true;\n  \
             losos.hardening.usbguard = true;\n}\n";
    let s = parse_settings(body);
    assert!(s.hardening_malloc.on());
    assert!(s.hardening_nosmt.on());
    assert!(s.hardening_usbguard.on());
}

#[test]
fn missing_keys_fall_back_per_field() {
    let s = parse_settings("{ ... }:\n{\n  losos.hostName = \"box2\";\n}\n");
    assert_eq!(s.host_name, "box2");
    // everything else stays at the default
    assert!(!s.gpu_enable.on());
    assert!(!s.sharing_my_storage.on());
}

#[test]
fn commented_out_assignments_are_ignored() {
    let s = parse_settings("{\n  # losos.hostName = \"ghost\";\n  losos.hostName = \"real\";\n}");
    assert_eq!(s.host_name, "real");
}

#[test]
fn legacy_cfd_enable_feeds_proxy_enable() {
    let s = parse_settings("{\n  losos.cfd.enable = true;\n}");
    assert!(s.proxy_enable.on());
}

#[test]
fn legacy_proxy_enable_feeds_the_tunnel_switch() {
    let s = parse_settings("{\n  losos.edgeGateway.tunnel.enable = true;\n}");
    assert!(s.proxy_enable.on());
    let s = parse_settings(
        "{\n  losos.edgeGateway.tunnel.enable = false;\n  losos.edgeGateway.tunnel.enable = true;\n}",
    );
    assert!(
        !s.proxy_enable.on(),
        "the current spelling wins over the retired proxy.enable"
    );
}

#[test]
fn a_trailing_comment_does_not_poison_the_value() {
    // Split on the first `=` and this read back as `"box2"; # default`.
    let s = parse_settings("{\n  losos.hostName = \"box2\"; # default\n}\n");
    assert_eq!(s.host_name, "box2");
}

#[test]
fn a_key_is_not_matched_by_a_longer_key_that_contains_it() {
    // `contains("losos.edgeGateway.tunnel.enable")` also matched `losos.edgeGateway.tunnel.enabled`.
    let s = parse_settings("{\n  losos.edgeGateway.tunnel.enabled = true;\n}\n");
    assert!(!s.proxy_enable.on(), "a different option must not be read");
}

#[test]
fn a_mention_in_a_trailing_comment_is_not_an_assignment() {
    // This line assigns gpu.enable; it merely *mentions* hostName.
    let s = parse_settings("{\n  losos.gpu.enable = true; # see losos.hostName\n}\n");
    assert_eq!(s.host_name, Settings::default().host_name);
    assert!(
        s.gpu_enable.on(),
        "the line assigns true and must be read as such"
    );
}

#[test]
fn a_one_line_module_body_parses() {
    // The closing brace used to end up inside the value.
    let s = parse_settings("{ losos.hostName = \"box2\"; }");
    assert_eq!(s.host_name, "box2");
}

#[test]
fn every_statement_on_a_line_is_an_assignment() {
    let body = r#"{ ... }: { losos.hostName = "a;b"; losos.noSuch.option = true; } # losos.c = 1;"#;
    assert_eq!(
        assignments(body),
        vec![
            ("hostName".to_string(), r#""a;b""#.to_string()),
            ("noSuch.option".to_string(), "true".to_string())
        ]
    );
    assert_eq!(lookup_nix("noSuch.option", body).as_deref(), Some("true"));
    assert!(
        validate_apply(r#"{ ... }: { losos.gpuEnable = true; losos.hostName = "${x}"; }"#).is_err()
    );
}

#[test]
fn assignments_lists_each_key_once_in_file_order() {
    let body = "{ ... }:\n{\n  losos.a = 1;\n  # losos.b = 2;\n  losos.c = \"x\"; # losos.d = 4\n  losos.a = 5;\n}\n";
    assert_eq!(
        assignments(body),
        vec![
            ("a".to_string(), "1".to_string()),
            ("c".to_string(), "\"x\"".to_string())
        ]
    );
}
