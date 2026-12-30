//! What the programs are asked and how their answers read.

use alloc::string::{String, ToString};

use losos_apps_core::apps::Action;
use losos_state_core::add_disk::{Probe, System};
use losos_state_core::backup::Kind;

use crate::curl::Curl;
use crate::disk::{Disks, Space};
use crate::git::Git;
use crate::output::Output;
use crate::tree::Listing;
use crate::unit::{AppUnit, BackupUnit};

#[test]
fn a_reason_is_the_first_line_that_says_something() {
    assert_eq!(Output::first_line(b"\n  \n fatal: no\nmore"), "fatal: no");
    assert_eq!(Output::first_line(b""), "");
}

#[test]
fn curls_last_line_is_the_status() {
    assert_eq!(Curl::answer("{\n}\n204").unwrap(), (204, "{\n}"));
    assert!(Curl::answer("204").is_err());
    assert!(Curl::answer("body\nnope").is_err());
    assert_eq!(Curl::any_answer("204"), (204, String::new()));
    assert_eq!(Curl::any_answer("body\nnope"), (0, "body".to_string()));
}

#[test]
fn the_repos_token_is_read_from_a_file_and_the_body_from_stdin() {
    let args = Curl::repos("http://127.0.0.1:3000", "/run/header", 1024);
    let has = |pair: [&str; 2]| args.windows(2).any(|found| found == pair);
    assert!(has(["--header", "@/run/header"]) && has(["--data-binary", "@-"]));
    assert!(has(["--write-out", "\n%{http_code}"]));
    assert_eq!(args.last().unwrap(), "http://127.0.0.1:3000/api/graphql");
}

#[test]
fn the_space_of_a_volume_is_read_in_bytes() {
    assert_eq!(
        Space::df(" 1B-blocks\n 1640000000\n", "size").unwrap(),
        1_640_000_000
    );
    assert!(Space::df("1B-blocks\n", "size").is_err());
    assert_eq!(Space::vgs("  512 4194304\n").unwrap(), (512, 4_194_304));
    let error = Space::vgs("  512\n").unwrap_err().to_string();
    assert!(error.starts_with("no extent size in vgs output"), "{error}");
}

#[test]
fn a_partition_or_a_mapping_leads_to_its_disk_once() {
    let printed = r#"{"blockdevices":[
        {"name":"/dev/sda","type":"disk","size":1,"tran":"sata","children":[
            {"name":"/dev/sda1","type":"part","size":1},
            {"name":"/dev/sda2","type":"part","size":1}]},
        {"name":"/dev/sdb","type":"disk","size":1,"tran":"usb"}]}"#;
    let devices = Probe::parse_all(printed).unwrap();
    let mut system = System::default();
    let parts = ["/dev/sda1", "/dev/sda2", "/dev/none"].map(ToString::to_string);
    Disks::add_to(&mut system, &devices, &parts);
    assert_eq!(*system.disks(), ["/dev/sda"]);
}

#[test]
fn a_credential_goes_to_the_servers_own_scheme_and_host() {
    let line = Git::credential("http://127.0.0.1:3000/", "losos", "abc");
    assert_eq!(line, "http://losos:abc@127.0.0.1:3000\n");
    assert_eq!(
        Git::credential("git.local", "losos", "abc"),
        "http://losos:abc@git.local\n"
    );
}

#[test]
fn a_log_reads_back_with_any_subject() {
    let log = Git::log("a1\x1f2026-01-01T00:00:00Z\x1ffix: a \x1f b\nbroken\n");
    assert_eq!(log.len(), 1);
    assert_eq!(log[0].sha(), "a1");
    assert_eq!(log[0].subject(), "fix: a \x1f b");
}

#[test]
fn a_commit_without_a_channel_line_is_its_own_base() {
    assert_eq!(Git::base("1700000000\0feat: a\n"), Some(1_700_000_000));
    assert_eq!(Git::base("soon\0feat: a\n"), None);
    assert_eq!(Git::base("1700000000"), None);
}

#[test]
fn git_answers_by_its_exit() {
    assert!(Git::verdict(Some(0), "git diff", b"").unwrap());
    assert!(!Git::verdict(Some(1), "git diff", b"").unwrap());
    let error = Git::verdict(None, "git diff", b"\nfatal: bad\n").unwrap_err();
    assert_eq!(error.to_string(), "git diff: fatal: bad");
}

#[test]
fn a_missing_path_is_told_from_a_failure() {
    assert!(Git::is_absent("fatal: path 'a' does not exist in 'HEAD'"));
    assert!(!Git::is_absent("fatal: not a git repository"));
}

#[test]
fn the_boxs_own_files_are_not_an_edit() {
    let args = Git::edited_args("a1");
    assert_eq!(args[..4], ["diff", "--quiet", "a1", "HEAD"]);
    assert!(args.contains(&":(exclude)modules/overrides.nix".to_string()));
}

#[test]
fn a_tree_keeps_what_the_owner_added() {
    let printed = "100644 blob a1\tcompose.yml\x000040000 tree b2\tnotes\0";
    let mut listing = Listing::without(printed, &["compose.yml"]);
    listing.add("c3", "compose.yml");
    let wanted = "0040000 tree b2\tnotes\x00100644 blob c3\tcompose.yml\0";
    assert_eq!(listing.as_bytes(), wanted.as_bytes());
}

#[test]
fn an_entry_becomes_an_index_line() {
    let file = "modules/overrides.nix";
    let entry = "100644 blob a1\tmodules/overrides.nix";
    let info = Listing::cache_info(entry, file).unwrap();
    assert_eq!(info.as_deref(), Some("100644,a1,modules/overrides.nix"));
    assert_eq!(Listing::cache_info("", file).unwrap(), None);
    assert!(Listing::cache_info("100644\tx", file).is_err());
}

#[test]
fn a_job_names_its_unit_log_and_password() {
    let backup = BackupUnit::build()
        .kind(Kind::Backup)
        .job("j1")
        .credential("backup-bucket")
        .log("/log")
        .dir("/dir")
        .password("/code")
        .script("/script")
        .done()
        .args();
    assert_eq!(backup[0], "--unit=losos-backup-j1");
    assert!(backup.contains(&"--setenv=RESTIC_PASSWORD_FILE=/code".to_string()));
    assert_eq!(backup.last().unwrap(), "/script");
    let app = AppUnit::build()
        .release("wiki")
        .action(Action::Install)
        .log("/log")
        .dir("/apps")
        .script("/script")
        .done()
        .args();
    assert_eq!(app[app.len() - 3..], ["/script", "install", "wiki"]);
}
