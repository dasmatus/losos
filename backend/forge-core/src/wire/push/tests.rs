use super::*;
use crate::wire::PktLine;
use alloc::format;

fn push(caps: &str, options: &[&str]) -> Vec<u8> {
    let zero = "0".repeat(40);
    let a = "a".repeat(40);
    let mut b = PktLine::of(&format!("{zero} {a} refs/heads/fix\0{caps}\n"));
    b.extend(PktLine::of(&format!("{a} {zero} refs/heads/old\n")));
    b.extend(PktLine::flush());
    for o in options {
        b.extend(PktLine::of(&format!("{o}\n")));
    }
    if !options.is_empty() {
        b.extend(PktLine::flush());
    }
    b.extend(b"PACK....");
    b
}

#[test]
fn a_push_names_its_refs_and_options() {
    let body = push(
        "report-status push-options agent=git/2.50",
        &["worktree=fix-backup", "computer=laptop", "ci.skip"],
    );
    let read = Push::parse(&body).unwrap();
    assert_eq!(read.updates.len(), 2);
    assert_eq!(read.updates[0].name, "refs/heads/fix");
    assert_eq!(read.updates[0].new, "a".repeat(40));
    assert_eq!(
        read.options,
        ["worktree=fix-backup", "computer=laptop", "ci.skip"]
    );
}

#[test]
fn a_push_without_options_has_none() {
    let read = Push::parse(&push("report-status", &[])).unwrap();
    assert_eq!(read.updates.len(), 2);
    assert_eq!(read.options, [] as [String; 0]);
}

#[test]
fn a_cut_off_preamble_is_not_read() {
    let body = push("push-options", &["worktree=w"]);
    assert!(Push::parse(&body[..20]).is_none());
    assert!(Push::parse(b"garbage").is_none());
}

#[test]
fn a_shallow_line_is_read_around_and_never_a_command() {
    let mut body = PktLine::of(&format!("shallow {}\n", "b".repeat(40)));
    body.extend(push("report-status", &[]));
    assert_eq!(Push::parse(&body).unwrap().updates.len(), 2);
    assert_eq!(Push::refs(&body), None);
}

#[test]
fn capabilities_are_after_the_first_commands_nul() {
    let body = push("report-status quiet", &[]);
    assert_eq!(Push::capabilities(&body), ["report-status", "quiet"]);
    assert_eq!(Push::capabilities(b"0000"), [] as [String; 0]);
    assert_eq!(Push::capabilities(b"0004"), [] as [String; 0]);
}
