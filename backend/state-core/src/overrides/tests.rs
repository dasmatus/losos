use super::*;
use crate::model::Settings;
use alloc::string::ToString;
use alloc::vec;

mod apply;
mod changes;
mod patch;
mod retired;

#[test]
fn hash_inside_a_string_is_part_of_the_value() {
    let line = r#"  losos.upgradeFlakeUri = "git+file:///etc/nixos#install"; # the default"#;
    assert_eq!(
        Line::new(line).assignment(),
        Some((
            "upgradeFlakeUri".to_string(),
            r#""git+file:///etc/nixos#install""#.to_string()
        ))
    );
    assert_eq!(
        Line::new(r##"  losos.hostName = "a\"#b"; # c"##).assignment(),
        Some(("hostName".to_string(), r##""a\"#b""##.to_string()))
    );
    assert_eq!(
        Line::new("  losos.x = true; # a # b").assignment(),
        Some(("x".to_string(), "true".to_string()))
    );
}

#[test]
fn parses_the_committed_default_body() {
    let s = Overrides(Overrides::shipped()).settings();
    assert_eq!(s, Settings::default());
}

/// Compares parses, not bytes: the headers differ on purpose (`_:` against
/// `{ ... }:`) and the module carries comments. The path reaches outside
/// this crate, which is fine while `doCheck` stays off.
#[test]
fn the_committed_module_and_the_constant_agree() {
    let module = include_str!("../../../../modules/overrides.nix");
    assert_eq!(
        Overrides(module).settings(),
        Overrides(Overrides::shipped()).settings(),
        "modules/overrides.nix and Overrides::shipped() have drifted; \
         factory-reset would silently change settings"
    );
}

/// Every hardening default is `false`, and so is a key that never matches;
/// flipping all three tells the two apart.
#[test]
fn hardening_flags_are_read_from_the_file() {
    let body = "{ ... }:\n{\n  \
         losos.hardening.malloc = true;\n  \
         losos.hardening.nosmt = true;\n  \
         losos.hardening.usbguard = true;\n}\n";
    let s = Overrides(body).settings();
    assert!(s.hardening_malloc().on());
    assert!(s.hardening_nosmt().on());
    assert!(s.hardening_usbguard().on());
}

#[test]
fn missing_keys_fall_back_per_field() {
    let s = Overrides("{ ... }:\n{\n  losos.hostName = \"box2\";\n}\n").settings();
    assert_eq!(*s.host_name(), "box2");
    // everything else stays at the default
    assert!(!s.gpu_enable().on());
    assert!(!s.sharing_my_storage().on());
}

#[test]
fn commented_out_assignments_are_ignored() {
    let s =
        Overrides("{\n  # losos.hostName = \"ghost\";\n  losos.hostName = \"real\";\n}").settings();
    assert_eq!(*s.host_name(), "real");
}

#[test]
fn legacy_cfd_enable_feeds_proxy_enable() {
    let s = Overrides("{\n  losos.cfd.enable = true;\n}").settings();
    assert!(s.proxy_enable().on());
}

#[test]
fn legacy_proxy_enable_feeds_the_tunnel_switch() {
    let s = Overrides("{\n  losos.edgeGateway.tunnel.enable = true;\n}").settings();
    assert!(s.proxy_enable().on());
    let s = Overrides("{\n  losos.edgeGateway.tunnel.enable = false;\n  losos.edgeGateway.tunnel.enable = true;\n}").settings();
    assert!(
        !s.proxy_enable().on(),
        "the current spelling wins over the retired proxy.enable"
    );
}

#[test]
fn a_trailing_comment_does_not_poison_the_value() {
    // Split on the first `=` and this read back as `"box2"; # default`.
    let s = Overrides("{\n  losos.hostName = \"box2\"; # default\n}\n").settings();
    assert_eq!(*s.host_name(), "box2");
}

#[test]
fn a_key_is_not_matched_by_a_longer_key_that_contains_it() {
    // `contains("losos.edgeGateway.tunnel.enable")` also matched `losos.edgeGateway.tunnel.enabled`.
    let s = Overrides("{\n  losos.edgeGateway.tunnel.enabled = true;\n}\n").settings();
    assert!(
        !s.proxy_enable().on(),
        "a different option must not be read"
    );
}

#[test]
fn a_mention_in_a_trailing_comment_is_not_an_assignment() {
    // This line assigns gpu.enable; it merely *mentions* hostName.
    let s = Overrides("{\n  losos.gpu.enable = true; # see losos.hostName\n}\n").settings();
    assert_eq!(*s.host_name(), *Settings::default().host_name());
    assert!(
        s.gpu_enable().on(),
        "the line assigns true and must be read as such"
    );
}

#[test]
fn a_one_line_module_body_parses() {
    // The closing brace used to end up inside the value.
    let s = Overrides("{ losos.hostName = \"box2\"; }").settings();
    assert_eq!(*s.host_name(), "box2");
}

#[test]
fn the_compute_window_reads_back_from_the_two_keys() {
    let s = Overrides("{\n  losos.cluster.enable = true;\n  losos.cluster.shareCompute = true;\n  losos.cluster.computeWindow.start = \"01:30\";\n  losos.cluster.computeWindow.end = \"05:45\";\n}\n").settings();
    assert!(s.cluster_enable().on());
    assert!(s.share_compute().on());
    assert_eq!(*s.compute_window_start(), "01:30");
    assert_eq!(*s.compute_window_end(), "05:45");
}

#[test]
fn every_statement_on_a_line_is_an_assignment() {
    let body = r#"{ ... }: { losos.hostName = "a;b"; losos.noSuch.option = true; } # losos.c = 1;"#;
    assert_eq!(
        Overrides(body).assignments(),
        vec![
            ("hostName".to_string(), r#""a;b""#.to_string()),
            ("noSuch.option".to_string(), "true".to_string())
        ]
    );
    assert_eq!(
        Overrides(body).lookup("noSuch.option").as_deref(),
        Some("true")
    );
    assert!(
        Overrides(r#"{ ... }: { losos.gpuEnable = true; losos.hostName = "${x}"; }"#)
            .check_apply()
            .is_err()
    );
}

#[test]
fn assignments_lists_each_key_once_in_file_order() {
    let body = "{ ... }:\n{\n  losos.a = 1;\n  # losos.b = 2;\n  losos.c = \"x\"; # losos.d = 4\n  losos.a = 5;\n}\n";
    assert_eq!(
        Overrides(body).assignments(),
        vec![
            ("a".to_string(), "1".to_string()),
            ("c".to_string(), "\"x\"".to_string())
        ]
    );
}
