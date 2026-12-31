//! Tests of `losos-ctl`.

use super::{prompt_firmware, validate_firmware_choice, Cli, Command, FirmwareMode, MenuInput};
use clap::Parser;
use std::time::Duration;

#[test]
fn firmware_choices_resolve_as_expected() {
    assert_eq!(FirmwareMode::parse("1"), Some(FirmwareMode::Bios));
    assert_eq!(FirmwareMode::parse("2"), Some(FirmwareMode::Uefi));
    assert_eq!(FirmwareMode::parse("3"), Some(FirmwareMode::Autodetect));
    assert_eq!(FirmwareMode::parse(""), Some(FirmwareMode::Autodetect));
    assert_eq!(FirmwareMode::parse("4"), None);

    assert_eq!(FirmwareMode::Bios.bios_override(), Some(true));
    assert_eq!(FirmwareMode::Uefi.bios_override(), Some(false));
    assert_eq!(FirmwareMode::Autodetect.bios_override(), None);
}

#[test]
fn uefi_install_requires_uefi_booted_installer() {
    assert!(validate_firmware_choice(Some(false), true).is_err());
    assert!(validate_firmware_choice(Some(false), false).is_ok());
    assert!(validate_firmware_choice(Some(true), true).is_ok());
    assert!(validate_firmware_choice(None, true).is_ok());
}

/// A scripted line source: each call pops the next answer.
fn script(mut answers: Vec<MenuInput>) -> impl FnMut(Duration) -> std::io::Result<MenuInput> {
    answers.reverse();
    move |_| Ok(answers.pop().unwrap_or(MenuInput::Eof))
}

#[test]
fn firmware_menu_retries_then_takes_a_valid_choice() {
    let mut out = Vec::new();
    let read = script(vec![
        MenuInput::Line("x\n".into()),
        MenuInput::Line("1\n".into()),
    ]);
    let got = prompt_firmware(read, Duration::from_secs(5), &mut out).unwrap();
    assert_eq!(got, Some(true));
    assert!(String::from_utf8(out)
        .unwrap()
        .contains("Choose 1, 2, or 3."));
}

#[test]
fn firmware_menu_autodetects_on_timeout_and_on_eof() {
    // Unattended boot: nobody types, so the menu must not block the install.
    let mut out = Vec::new();
    let got = prompt_firmware(script(vec![MenuInput::Timeout]), Duration::ZERO, &mut out);
    assert_eq!(got.unwrap(), None);
    assert!(String::from_utf8(out).unwrap().contains("autodetecting"));

    let got = prompt_firmware(script(vec![]), Duration::from_secs(5), &mut Vec::new());
    assert_eq!(got.unwrap(), None);
}

#[test]
fn firmware_menu_deadline_is_overall() {
    // Each re-prompt gets only what is left, never a fresh 30 s.
    let mut budgets = Vec::new();
    let mut first = true;
    let read = |left: Duration| {
        budgets.push(left);
        if std::mem::take(&mut first) {
            std::thread::sleep(Duration::from_millis(20));
            Ok(MenuInput::Line("nope\n".into()))
        } else {
            Ok(MenuInput::Timeout)
        }
    };
    prompt_firmware(read, Duration::from_millis(200), &mut Vec::new()).unwrap();
    assert!(budgets[1] < budgets[0], "{budgets:?}");
}

fn install_drives(argv: &[&str]) -> Option<Vec<String>> {
    let cli = Cli::try_parse_from(argv).unwrap();
    match cli.command {
        Command::Install(install) => install.drives.map(|d| d.0),
        _ => panic!("not the install subcommand"),
    }
}

#[test]
fn provision_takes_an_address_and_the_installer_flags() {
    let cli = Cli::try_parse_from([
        "losos-ctl",
        "provision",
        "--lease",
        "http://192.168.1.2:8443/netboot/lease/t",
        "--drives",
        "vdb",
    ])
    .unwrap();
    match cli.command {
        Command::Provision(p) => {
            assert_eq!(
                p.lease().as_deref(),
                Some("http://192.168.1.2:8443/netboot/lease/t")
            );
            let drives = p.install().drives.clone().map(|d| d.0);
            assert_eq!(drives, Some(vec!["vdb".to_string()]));
        }
        _ => panic!("not the provision subcommand"),
    }
}

#[test]
fn drives_flag_parses_a_comma_list() {
    // clap reads `Option<Vec<_>>` as "many values of _", so a parser that
    // returns the whole Vec panicked on first access instead of parsing.
    assert_eq!(
        install_drives(&["losos-ctl", "install", "--drives", "vdb, /dev/vdc,,"]),
        Some(vec!["vdb".to_string(), "/dev/vdc".to_string()])
    );
    assert_eq!(install_drives(&["losos-ctl", "install"]), None);
    assert!(Cli::try_parse_from(["losos-ctl", "install", "--drives", " , "]).is_err());
}
