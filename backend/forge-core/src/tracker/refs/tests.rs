use super::*;
use alloc::string::ToString;
use alloc::vec;

fn r(t: Target, closes: bool) -> Reference {
    Reference {
        target: t,
        closes,
        replaces: false,
    }
}

fn replaces(target: Target) -> Reference {
    Reference {
        target,
        closes: true,
        replaces: true,
    }
}

#[test]
fn closing_words_close_what_follows() {
    assert_eq!(
        Reference::all_in("Fixes LOS-12"),
        vec![r(Target::Key("LOS".into(), 12), true)]
    );
    assert_eq!(
        Reference::all_in("closes #3, #4 and matus/site#5\n\nSee LOS-1."),
        vec![
            r(Target::Local(3), true),
            r(Target::Local(4), true),
            r(Target::Repo("matus".into(), "site".into(), 5), true),
            r(Target::Key("LOS".into(), 1), false),
        ]
    );
    assert_eq!(
        Reference::all_in("Resolved: LOS-2"),
        vec![r(Target::Key("LOS".into(), 2), true)]
    );
}

#[test]
fn replaces_closes_what_follows_too() {
    assert_eq!(
        Reference::all_in("Replaces #12, #13 and LOS-4.\n\nSee #14."),
        vec![
            replaces(Target::Local(12)),
            replaces(Target::Local(13)),
            replaces(Target::Key("LOS".into(), 4)),
            r(Target::Local(14), false),
        ]
    );
    assert_eq!(
        Reference::all_in("Replaced: matus/site#5"),
        vec![replaces(Target::Repo("matus".into(), "site".into(), 5))]
    );
    assert_eq!(
        Reference::all_in("Fixes #3\n\nReplaces #3"),
        vec![replaces(Target::Local(3))],
        "named both ways it is replaced"
    );
}

#[test]
fn a_replaced_thing_does_not_close_its_replacement() {
    for text in [
        "Replaced by #20",
        "Replaces the parser from #20",
        "This replaces it, see #20",
    ] {
        assert_eq!(
            Reference::all_in(text),
            vec![r(Target::Local(20), false)],
            "{text}"
        );
    }
    assert_eq!(
        Reference::all_in("Replace #12 with #20"),
        vec![replaces(Target::Local(12)), r(Target::Local(20), false)]
    );
}

#[test]
fn a_mention_is_a_link_only() {
    assert_eq!(
        Reference::all_in("Start on LOS-7 (needs #2)"),
        vec![
            r(Target::Key("LOS".into(), 7), false),
            r(Target::Local(2), false)
        ]
    );
    assert_eq!(
        Reference::all_in("fix the thing in LOS-7"),
        vec![r(Target::Key("LOS".into(), 7), false)]
    );
}

#[test]
fn named_twice_closes_once() {
    assert_eq!(
        Reference::all_in("LOS-3: tidy\n\nFixes LOS-3"),
        vec![r(Target::Key("LOS".into(), 3), true)]
    );
}

#[test]
fn code_and_ordinary_words_name_nothing() {
    assert_eq!(
        Reference::all_in("```\nfixes #1\n```\nfix-3 is a branch, not-an-issue").len(),
        0
    );
    assert_eq!(Reference::all_in("utf-8 and x-1 and #0").len(), 0);
}

#[test]
fn mentions_are_people() {
    assert_eq!(
        People::mentioned("@eva and @Matus, write to eva@box.local. @eva"),
        vec!["eva".to_string(), "matus".to_string()]
    );
    assert_eq!(People::mentioned("```\n@eva\n```"), [] as [String; 0]);
}

#[test]
fn a_branch_names_an_issue_too() {
    let key = Target::Key("LOS".into(), 12);
    for branch in ["los-12-backup", "matus/LOS-12", "eva:los_12"] {
        assert_eq!(Target::of_branch(branch), Some(key.clone()), "{branch}");
    }
    assert_eq!(Target::of_branch("main"), None);
    assert_eq!(
        Reference::of_pull("Fixes LOS-12", "", Some("los-12-backup")),
        vec![r(key.clone(), true)],
        "the branch adds nothing the text said"
    );
    assert_eq!(
        Reference::of_pull("Backups", "See #3", Some("los-12-backup")),
        vec![r(Target::Local(3), false), r(key, false)]
    );
}
