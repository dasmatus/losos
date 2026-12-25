use super::*;

#[test]
fn validate_apply_rules_fire_in_order() {
    assert_eq!(validate_apply("   \n "), Err("empty nix config"));
    assert_eq!(
        validate_apply("{ services.foo = 1; }"),
        Err("nix config must reference losos.* options")
    );
    assert_eq!(
        validate_apply("losos.hostName = \"x\";"),
        Err("nix config must be a module body (missing '{')")
    );
    assert!(validate_apply("{ losos.hostName = \"x\"; }").is_ok());
}

#[test]
fn valid_host_names_are_accepted() {
    for h in ["x", "mattbox", "box-2", "a-b-c", &"a".repeat(63)] {
        assert!(valid_host_name(h), "{h:?} should be valid");
    }
}

#[test]
fn invalid_host_names_are_rejected() {
    for h in [
        "",              // empty
        "-box",          // leading hyphen
        "box-",          // trailing hyphen
        "my box",        // space
        "a/b",           // slash
        "box.local",     // dot: this is one label, not an FQDN
        "box_2",         // underscore is not legal in a hostname
        &"a".repeat(64), // 63 is the limit
    ] {
        assert!(!valid_host_name(h), "{h:?} should be rejected");
    }
}

#[test]
fn apply_rejects_a_hostname_that_would_brick_the_box() {
    // The browser checks these too, but a token holder can POST directly.
    assert!(validate_apply("{ losos.hostName = \"my box\"; }").is_err());
    assert!(validate_apply("{ losos.hostName = \"-box\"; }").is_err());
    assert!(validate_apply("{ losos.hostName = \"\"; }").is_err());
}

#[test]
fn apply_rejects_nix_interpolation_in_the_hostname() {
    // Evaluated as root by nixos-rebuild; this one splices the admin token
    // into the generated config.
    let body =
        "{ losos.hostName = \"a${builtins.readFile \"/var/secrets/losos-admin-token\"}b\"; }";
    // The shape gate refuses it before the hostName rule reads it.
    assert_eq!(
        validate_apply(body),
        Err(ShapeError::Interpolation.message())
    );
}

#[test]
fn apply_without_a_hostname_is_left_alone() {
    // Not every apply touches hostName; the check must not demand one.
    assert!(validate_apply("{ losos.sharingMyStorage = true; }").is_ok());
}

#[test]
fn the_compute_window_reads_back_from_the_two_keys() {
    let s = parse_settings(
        "{\n  losos.cluster.enable = true;\n  losos.cluster.shareCompute = true;\n  losos.cluster.computeWindow.start = \"01:30\";\n  losos.cluster.computeWindow.end = \"05:45\";\n}\n",
    );
    assert!(s.cluster_enable.on());
    assert!(s.share_compute.on());
    assert_eq!(s.compute_window_start, "01:30");
    assert_eq!(s.compute_window_end, "05:45");
}

#[test]
fn valid_times_of_day_are_accepted() {
    for t in ["00:00", "23:59", "07:00", "23:00"] {
        assert!(valid_hhmm(t), "{t:?} should be valid");
    }
}

#[test]
fn invalid_times_of_day_are_rejected() {
    for t in [
        "24:00",  // hour out of range
        "7:00",   // unpadded hour: not what <input type="time"> emits
        "23:60",  // minute out of range
        "23:5",   // too short
        "",       // empty
        "1:2:3",  // seconds, and the wrong length
        "23-00",  // right length, wrong separator
        "ab:cd",  // right shape, not digits
        "23:00 ", // trailing space
    ] {
        assert!(!valid_hhmm(t), "{t:?} should be rejected");
    }
}

#[test]
fn apply_rejects_a_window_that_is_not_a_time_of_day() {
    // The messages are part of the HTTP contract; the SPA shows them
    // verbatim.
    assert_eq!(
        validate_apply("{ losos.cluster.computeWindow.start = \"24:00\"; }"),
        Err("computeWindowStart must be HH:MM, 00:00-23:59")
    );
    assert_eq!(
        validate_apply("{ losos.cluster.computeWindow.end = \"7:0\"; }"),
        Err("computeWindowEnd must be HH:MM, 00:00-23:59")
    );
}

#[test]
fn apply_accepts_one_window_key_on_its_own() {
    // Each key is checked only when the body sets it, so moving the start
    // time must not require restating the end.
    assert!(validate_apply("{ losos.cluster.computeWindow.start = \"23:00\"; }").is_ok());
    assert!(validate_apply("{ losos.cluster.computeWindow.end = \"07:00\"; }").is_ok());
    // A window that wraps midnight is the default, not an error. One
    // assignment per line: `lookup_nix` splits on the *first* `=`, so two
    // assignments crammed onto one line are not a shape this parser reads
    // and not a shape the SPA ever generates.
    assert!(
        validate_apply(
            "{\n  losos.cluster.computeWindow.start = \"23:00\";\n  losos.cluster.computeWindow.end = \"07:00\";\n}\n"
        )
        .is_ok()
    );
}
