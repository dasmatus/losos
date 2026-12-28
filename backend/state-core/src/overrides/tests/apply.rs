use super::*;

#[test]
fn validate_apply_rules_fire_in_order() {
    assert_eq!(Overrides("   \n ").check_apply(), Err("empty nix config"));
    assert_eq!(
        Overrides("{ services.foo = 1; }").check_apply(),
        Err("nix config must reference losos.* options")
    );
    assert_eq!(
        Overrides("losos.hostName = \"x\";").check_apply(),
        Err("nix config must be a module body (missing '{')")
    );
    assert!(Overrides("{ losos.hostName = \"x\"; }")
        .check_apply()
        .is_ok());
}

#[test]
fn valid_host_names_are_accepted() {
    for h in ["x", "mattbox", "box-2", "a-b-c", &"a".repeat(63)] {
        assert!(HostName::is_valid(h), "{h:?} should be valid");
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
        assert!(!HostName::is_valid(h), "{h:?} should be rejected");
    }
}

#[test]
fn apply_rejects_a_hostname_that_would_brick_the_box() {
    // The browser checks these too, but a token holder can POST directly.
    assert!(Overrides("{ losos.hostName = \"my box\"; }")
        .check_apply()
        .is_err());
    assert!(Overrides("{ losos.hostName = \"-box\"; }")
        .check_apply()
        .is_err());
    assert!(Overrides("{ losos.hostName = \"\"; }")
        .check_apply()
        .is_err());
}

#[test]
fn apply_rejects_nix_interpolation_in_the_hostname() {
    // Evaluated as root by nixos-rebuild; this one splices the admin token
    // into the generated config.
    let body =
        "{ losos.hostName = \"a${builtins.readFile \"/var/secrets/losos-admin-token\"}b\"; }";
    // The shape gate refuses it before the hostName rule reads it.
    assert_eq!(
        Overrides(body).check_apply(),
        Err(ShapeError::Interpolation.message())
    );
}

#[test]
fn apply_without_a_hostname_is_left_alone() {
    // Not every apply touches hostName; the check must not demand one.
    assert!(Overrides("{ losos.sharingMyStorage = true; }")
        .check_apply()
        .is_ok());
}

#[test]
fn valid_times_of_day_are_accepted() {
    for t in ["00:00", "23:59", "07:00", "23:00"] {
        assert!(TimeOfDay::is_valid(t), "{t:?} should be valid");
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
        assert!(!TimeOfDay::is_valid(t), "{t:?} should be rejected");
    }
}

#[test]
fn apply_rejects_a_window_that_is_not_a_time_of_day() {
    // The messages are part of the HTTP contract; the SPA shows them
    // verbatim.
    assert_eq!(
        Overrides("{ losos.cluster.computeWindow.start = \"24:00\"; }").check_apply(),
        Err("computeWindowStart must be HH:MM, 00:00-23:59")
    );
    assert_eq!(
        Overrides("{ losos.cluster.computeWindow.end = \"7:0\"; }").check_apply(),
        Err("computeWindowEnd must be HH:MM, 00:00-23:59")
    );
}

#[test]
fn apply_accepts_one_window_key_on_its_own() {
    // Each key is checked only when the body sets it, so moving the start
    // time must not require restating the end.
    assert!(
        Overrides("{ losos.cluster.computeWindow.start = \"23:00\"; }")
            .check_apply()
            .is_ok()
    );
    assert!(
        Overrides("{ losos.cluster.computeWindow.end = \"07:00\"; }")
            .check_apply()
            .is_ok()
    );
    // A window that wraps midnight is the default, not an error. One
    // assignment per line: `Overrides::lookup` splits on the *first* `=`, so two
    // assignments crammed onto one line are not a shape this parser reads
    // and not a shape the SPA ever generates.
    assert!(
        Overrides("{\n  losos.cluster.computeWindow.start = \"23:00\";\n  losos.cluster.computeWindow.end = \"07:00\";\n}\n").check_apply()
        .is_ok()
    );
}
