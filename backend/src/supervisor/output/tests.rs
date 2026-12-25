use super::*;

fn reason(text: &str) -> String {
    let lines: Vec<String> = text.lines().map(str::to_string).collect();
    Reason(&lines).line()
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
fn only_the_units_own_words_are_read() {
    let args = Journal("losos-rebuild-1-2-3".to_string()).args(Lines::Ending);
    assert!(args.contains(&"_SYSTEMD_UNIT=losos-rebuild-1-2-3.service".to_string()));
    assert!(
        args.iter().all(|arg| !arg.starts_with("--unit")),
        "{args:?}"
    );
}
