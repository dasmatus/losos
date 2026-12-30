use super::*;
use crate::model::RebuildState;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

#[test]
fn unit_name_matches_the_shipped_contract() {
    assert_eq!(RebuildUnit::name("20260821-1"), "losos-rebuild-20260821-1");
}

#[test]
fn the_rebuild_is_impure_so_the_box_keeps_its_own_files() {
    // flake.nix reads install-target.nix and overrides.nix from
    // /etc/nixos only under --impure; drop the flag and a remote flake
    // ref resets the box to the published defaults.
    assert_eq!(
        RebuildUnit::command("/etc/nixos#install"),
        [
            "nixos-rebuild",
            "switch",
            "--flake",
            "/etc/nixos#install",
            "--impure"
        ]
    );
}

#[test]
fn an_exit_code_maps_to_success_or_failure() {
    let done = Outcome::exited(0, "");
    assert_eq!(done.state, RebuildState::Done);
    assert_eq!(done.progress, 100);
    assert_eq!(done.message, "rebuild complete");
    let failed = Outcome::exited(1, "error: evaluation failed");
    assert_eq!(failed.state, RebuildState::Failed);
    assert_eq!(failed.progress, 0);
    assert!(failed.message.contains("evaluation failed"));
    // no reason => no trailing colon
    assert_eq!(Outcome::exited(2, "").message, "rebuild failed (exit 2)");
}

fn reason(text: &str) -> String {
    let lines: Vec<String> = text.lines().map(ToString::to_string).collect();
    Reason::new(&lines).line().to_string()
}

#[test]
fn the_reason_is_the_error_above_the_command_that_failed() {
    let said = "building the system configuration...\n\
        path \"/etc/nixos\" does not contain a 'flake.nix', searching up\n\
        error: could not find a flake.nix file\n\
        Command 'nix build --print-out-paths' returned non-zero exit status 1.\n";
    assert_eq!(reason(said), "error: could not find a flake.nix file");
}

#[test]
fn a_trace_gives_its_last_error_and_not_its_first_line() {
    let said = "error:\n       … while calling the 'seq' builtin\n\n       \
        error: attribute 'foo' missing\n       at /etc/nixos/flake.nix:3:1:\n\
        Command 'nix build' returned non-zero exit status 1.";
    assert_eq!(reason(said), "error: attribute 'foo' missing");
}

#[test]
fn a_failed_unit_is_named_and_not_its_status() {
    let said = "warning: the following units failed: losos-chat.service\n\
        × losos-chat.service - LosOS Chat\n\
        \x20    Active: failed (Result: exit-code)\n\
        \x20       CPU: 56.469s\n\n\
        Command 'switch-to-configuration switch' returned non-zero exit status 4.";
    assert_eq!(
        reason(said),
        "warning: the following units failed: losos-chat.service"
    );
}

#[test]
fn output_with_no_error_line_gives_the_last_line_that_says_something() {
    let said = "Failed to start losos-chat.service\n\
        Command 'switch-to-configuration switch' returned non-zero exit status 4.\n\n";
    assert_eq!(reason(said), "Failed to start losos-chat.service");
    let alone = "Command 'nix build' returned non-zero exit status 1.";
    assert_eq!(reason(alone), alone);
    assert_eq!(reason(""), "");
}

#[test]
fn a_syntax_error_names_the_file() {
    let said = [
        "       error: syntax error, unexpected end of file",
        "       at /nix/store/abc-source/modules/overrides.nix:1:1:",
        "Command 'nix build' returned non-zero exit status 1.",
    ]
    .map(ToString::to_string);
    assert_eq!(
        Reason::new(&said).sentence(),
        "error: syntax error, unexpected end of file \
        at /nix/store/abc-source/modules/overrides.nix:1:1"
    );
    assert_eq!(Reason::new(&said[2..]).sentence(), said[2]);
}
