use super::*;

#[test]
fn the_rebuild_unit_inherits_the_daemons_path() {
    // Without it PID 1 starts nixos-rebuild with systemd's compiled-in
    // PATH, which has no nix and no git on NixOS.
    let paths = Paths::build()
        .state_dir("/var/lib/losos".into())
        .overrides_file("/etc/nixos/modules/overrides.nix".into())
        .flake_ref("/etc/nixos#install".to_string())
        .config_dir("/etc/nixos".into())
        .options_file("/etc/losos/options.json".into())
        .done();
    let args = launch_args(&paths, "20260821-1");
    assert!(args.contains(&"--setenv=PATH".to_string()), "{args:?}");
    // Every systemd-run option comes before the command, or systemd-run
    // would hand it to nixos-rebuild as an argument instead.
    let command_at = args.iter().position(|a| a == "nixos-rebuild").unwrap();
    assert!(
        args[..command_at].iter().all(|a| a.starts_with("--")),
        "{args:?}"
    );
    assert_eq!(
        args[command_at..],
        RebuildUnit::command("/etc/nixos#install")
    );
    assert!(args.contains(&"--unit=losos-rebuild-20260821-1".to_string()));
    // Its output stays in the journal, for Settings › Logs and reports.
    assert!(
        !args.iter().any(|a| a.contains("StandardOutput")),
        "{args:?}"
    );
}
