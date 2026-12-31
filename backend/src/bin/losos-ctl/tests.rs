//! Tests of `losos-ctl`.

use super::{Cli, Command};
use clap::Parser;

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
