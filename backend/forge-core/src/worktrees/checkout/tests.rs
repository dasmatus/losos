use super::*;
use crate::wire::PktLine;
use alloc::format;
use alloc::vec::Vec;

fn push(option: &str) -> Vec<u8> {
    let zero = CommitId::none();
    let head = "a".repeat(40);
    let mut body = PktLine::of(&format!(
        "{zero} {head} refs/heads/fix\0report-status push-options\n"
    ));
    body.extend(PktLine::of(&format!("{zero} {head} refs/tags/v1\n")));
    body.extend(PktLine::of(&format!("{head} {zero} refs/heads/old\n")));
    body.extend(PktLine::flush());
    body.extend(PktLine::of(&format!("{option}\n")));
    body.extend(PktLine::flush());
    body
}

#[test]
fn options_name_a_worktree_and_its_computer() {
    let options = ["worktree=fix-backup", "computer=laptop", "ci.skip"].map(String::from);
    assert_eq!(
        Checkout::named_in(&options),
        Some(("fix-backup".to_string(), "laptop".to_string()))
    );
    assert_eq!(Checkout::named_in(&[]), None);
    assert_eq!(Checkout::named_in(&["worktree=".into()]), None);
    assert_eq!(
        Checkout::named_in(&["worktree=x".into()]),
        Some(("x".to_string(), String::new()))
    );
}

#[test]
fn the_last_branch_pushed_is_the_one_the_worktree_is_on() {
    let found = Checkout::of_push(&push("worktree=w")).unwrap();
    assert_eq!(found.branch, "fix");
    assert_eq!(found.head, "a".repeat(40));
    assert_eq!((found.name.as_str(), found.computer.as_str()), ("w", ""));
    assert_eq!(Checkout::of_push(&push("ci.skip")), None);
    assert_eq!(Checkout::of_push(b"garbage"), None);
}
