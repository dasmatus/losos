use alloc::vec::Vec;

use super::Written;
use crate::Kind;

fn at(text: &str) -> Written {
    Written::new(Kind::CloudInit, text)
}

#[test]
fn an_empty_file_begins_with_its_first_line() {
    assert_eq!(at("|").names(), ["#cloud-config"]);
    assert_eq!(
        at("#clo|").writes("#cloud-config").as_deref(),
        Some("#cloud-config\n")
    );
    assert_eq!(at("#cloud-config\n|").names()[..2], ["hostname", "fqdn"]);
}

#[test]
fn users_and_files_offer_their_keys() {
    let user = at("#cloud-config\nusers:\n  - name: ana\n    |");
    assert!(user.has("sudo") && user.has("ssh_authorized_keys") && !user.has("name"));
    let file = at("#cloud-config\nwrite_files:\n  - |");
    let writes = file.writes("path");
    assert_eq!(writes.as_deref(), Some("path: ${1}"));
    assert_eq!(
        at("#cloud-config\npower_state:\n  mode: |").names(),
        ["poweroff", "reboot", "halt"]
    );
}

#[test]
fn a_script_is_left_alone() {
    let script = at("#!/bin/sh\necho: [\n|");
    assert_eq!(script.offers(), []);
    assert_eq!(script.flaws(), []);
}

#[test]
fn a_file_without_its_first_line_is_marked() {
    assert_eq!(at("users: []\n").says(), ["header"]);
    assert_eq!(at("#cloud-config\nusers: []\n").says(), Vec::<&str>::new());
}
