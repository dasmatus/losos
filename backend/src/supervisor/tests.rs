use super::*;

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
    // Its output stays in the journal, for Settings › Logs and reports.
    assert!(
        !args.iter().any(|a| a.contains("StandardOutput")),
        "{args:?}"
    );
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
