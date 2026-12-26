use super::*;

fn args(list: &[&str]) -> Vec<String> {
    std::iter::once("losos")
        .chain(list.iter().copied())
        .map(str::to_string)
        .collect()
}

#[test]
fn the_command_is_consistent() {
    Words::localized().debug_assert();
}

#[test]
fn the_old_command_lines_still_parse() {
    let cli = parse(&args(&[
        "login",
        "https://box.local",
        "--fingerprint",
        "AB CD",
    ]))
    .unwrap();
    assert!(matches!(
        cli.command,
        Some(Command::Login {
            fingerprint: Some(_),
            ..
        })
    ));
    let cli = parse(&args(&["call", "GET", "/api/state", "--host", "box.local"])).unwrap();
    assert_eq!(cli.global.host.as_deref(), Some("box.local"));
    let cli = parse(&args(&["edge", "escrow", "releaser", "--new"])).unwrap();
    assert!(matches!(
        cli.command,
        Some(Command::Edge {
            command: EdgeCommand::Escrow {
                command: EscrowCommand::Releaser {
                    make: true,
                    replace: false
                }
            }
        })
    ));
    let cli = parse(&args(&["key", "import", "--gpg", "me@example.org"])).unwrap();
    assert!(matches!(
        cli.command,
        Some(Command::Key {
            command: KeyCommand::Import {
                gpg: Some(_),
                file: None
            }
        })
    ));
    let cli = parse(&args(&["https://box.local"])).unwrap();
    assert_eq!(cli.url.as_deref(), Some("https://box.local"));
    assert!(cli.command.is_none());
    let cli = parse(&args(&["ci", "setup", "--edge", "e.example"])).unwrap();
    assert!(
        matches!(cli.command, Some(Command::Ci { command: CiCommand::Setup { ref repo, .. } }) if repo == "dasmatus/losos")
    );
    let cli = parse(&args(&["cloud", "setup", "--device", "work pc"])).unwrap();
    assert!(
        matches!(cli.command, Some(Command::Cloud { command: CloudCommand::Setup { device: Some(ref d) } }) if d == "work pc")
    );
    let cli = parse(&args(&["git", "credential", "get"])).unwrap();
    assert!(matches!(
        cli.command,
        Some(Command::Repos {
            command: ReposCommand::Credential { .. }
        })
    ));
    let cli = parse(&args(&["agents", "install", "codex", "zed", "--yes"])).unwrap();
    assert!(
        matches!(cli.command, Some(Command::Agents { command: Some(AgentsCommand::Install { ref tools, yes: true }) }) if tools == &["codex", "zed"])
    );
    let cli = parse(&args(&["agents"])).unwrap();
    assert!(matches!(
        cli.command,
        Some(Command::Agents { command: None })
    ));
    let cli = parse(&args(&["mcp", "--host", "box.local"])).unwrap();
    assert!(matches!(cli.command, Some(Command::Mcp)));
    assert!(parse(&args(&["edge", "escrow", "releaser", "--new", "--replace"])).is_err());
    assert!(parse(&args(&["key", "import"])).is_err());
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn an_editor_starts_the_language_server() {
    let cli = parse(&args(&["lsp"])).unwrap();
    assert!(matches!(cli.command, Some(Command::Lsp)));
}

#[test]
fn self_update_parses() {
    let cli = parse(&args(&["self-update"])).unwrap();
    assert!(matches!(
        cli.command,
        Some(Command::SelfUpdate {
            check: false,
            tag: None,
            force: false
        })
    ));
    let cli = parse(&args(&["self-update", "--check"])).unwrap();
    assert!(matches!(
        cli.command,
        Some(Command::SelfUpdate {
            check: true,
            tag: None,
            force: false
        })
    ));
    let cli = parse(&args(&["self-update", "--tag", "v0.8.0", "--force"])).unwrap();
    assert!(matches!(
        cli.command,
        Some(Command::SelfUpdate {
            check: false,
            tag: Some(ref tag),
            force: true
        }) if tag == "v0.8.0"
    ));
}

#[test]
fn help_is_in_the_language_asked_for() {
    assert_eq!(
        lang_flag(&args(&["--lang", "sk", "hosts"])).as_deref(),
        Some("sk")
    );
    assert_eq!(
        lang_flag(&args(&["hosts", "--lang=de"])).as_deref(),
        Some("de")
    );
    let help = crate::i18n::with_locale(crate::i18n::Locale::De, || {
        Words::localized().render_help().to_string()
    });
    assert!(help.contains(&crate::i18n::template(
        "tui.help.cmd.hosts",
        &[],
        crate::i18n::Locale::De
    )));
}
