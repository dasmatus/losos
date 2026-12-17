use super::*;

#[test]
fn last_line_skips_blanks_and_trims() {
    let lines = vec![
        "first".to_string(),
        "  ".to_string(),
        "  last line  ".to_string(),
        String::new(),
    ];
    assert_eq!(last_log_line(&lines), "last line");
}

#[test]
fn last_line_is_empty_for_an_empty_log() {
    assert_eq!(last_log_line(&[]), "");
    assert_eq!(last_log_line(&[String::new(), "   ".to_string()]), "");
}

#[test]
fn last_line_is_capped() {
    let long = "x".repeat(500);
    assert_eq!(last_log_line(&[long]).chars().count(), LOG_LINE_CAP);
}

#[test]
fn running_states_mean_wait() {
    for s in ["active", "activating", "deactivating", "reloading"] {
        assert_eq!(classify_poll(s, "0"), Poll::Wait);
    }
}

#[test]
fn failed_unit_defaults_to_exit_one_when_status_is_unreadable() {
    assert_eq!(classify_poll("failed", ""), Poll::Done(1));
    assert_eq!(classify_poll("failed", "3"), Poll::Done(3));
}

#[test]
fn inactive_needs_a_readable_status() {
    assert_eq!(classify_poll("inactive", "0"), Poll::Done(0));
    assert_eq!(classify_poll("inactive", "junk"), Poll::Unknown);
}

#[test]
fn unrecognised_state_is_unknown() {
    assert_eq!(classify_poll("", ""), Poll::Unknown);
    assert_eq!(classify_poll("something-else", "0"), Poll::Unknown);
}

#[test]
fn unit_name_matches_the_shipped_contract() {
    assert_eq!(unit_name("20260821-1"), "losos-rebuild-20260821-1");
}

#[test]
fn the_rebuild_unit_inherits_the_daemons_path() {
    // Without it PID 1 starts nixos-rebuild with systemd's compiled-in
    // PATH, which has no nix and no git on NixOS.
    let paths = Paths {
        state_dir: "/var/lib/losos".into(),
        overrides_file: "/etc/nixos/modules/overrides.nix".into(),
        flake_ref: "/etc/nixos#install".to_string(),
        config_dir: "/etc/nixos".into(),
        options_file: "/etc/losos/options.json".into(),
    };
    let args = launch_args(&paths, "20260821-1");
    assert!(args.contains(&"--setenv=PATH".to_string()), "{args:?}");
    // Every systemd-run option comes before the command, or systemd-run
    // would hand it to nixos-rebuild as an argument instead.
    let command_at = args.iter().position(|a| a == "nixos-rebuild").unwrap();
    assert!(
        args[..command_at].iter().all(|a| a.starts_with("--")),
        "{args:?}"
    );
    assert_eq!(args[command_at..], rebuild_command("/etc/nixos#install"));
    assert!(args.contains(&"--unit=losos-rebuild-20260821-1".to_string()));
}

#[test]
fn the_rebuild_is_impure_so_the_box_keeps_its_own_files() {
    // flake.nix reads install-target.nix and overrides.nix from
    // /etc/nixos only under --impure; drop the flag and a remote flake
    // ref resets the box to the published defaults.
    assert_eq!(
        rebuild_command("/etc/nixos#install"),
        [
            "nixos-rebuild",
            "switch",
            "--flake",
            "/etc/nixos#install",
            "--impure"
        ]
    );
}
