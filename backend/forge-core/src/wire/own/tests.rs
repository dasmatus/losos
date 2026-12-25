use super::*;
use crate::wire::PktLine;

fn push(names: &[&str]) -> Vec<u8> {
    let mut body = Vec::new();
    for name in names {
        let line = format!("{} {} {name}\n", "0".repeat(40), "a".repeat(40));
        body.extend(PktLine::of(&line));
    }
    body.extend(PktLine::flush());
    body
}

#[test]
fn a_push_stays_under_its_authors_prefix() {
    let mine = "refs/heads/eva@kitchenbox.local/";
    let judge = |names: &[&str]| OwnPush::judge(&push(names), mine);
    assert_eq!(
        judge(&["refs/heads/eva@kitchenbox.local/fix"]),
        OwnPush::Allowed
    );
    let reason = "You may push only to branches under eva@kitchenbox.local/ here: \
                      name yours eva@kitchenbox.local/<name>.";
    for names in [
        &["refs/heads/main"][..],
        &["refs/heads/eva@kitchenbox.local/"],
        &["refs/heads/eva@kitchenbox.local/fix", "refs/heads/main"],
    ] {
        let refs: Vec<String> = names.iter().copied().map(String::from).collect();
        let report = RefusedPush::report(&refs, &[], reason);
        assert_eq!(judge(names), OwnPush::Reported(report));
    }
    assert_eq!(judge(&[]), OwnPush::Unread(reason.into()));
    assert_eq!(
        OwnPush::judge(b"garbage", mine),
        OwnPush::Unread(reason.into())
    );
}
