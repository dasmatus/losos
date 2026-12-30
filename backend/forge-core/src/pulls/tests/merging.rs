use super::super::{Branches, Ends, MergeAsk, MergeMessage, MergeStyle, Pushed, Standing, Why};
use super::Sample;
use crate::git::{Commit, MergeTree};
use alloc::string::{String, ToString};

impl Sample {
    fn commit(subject: &str) -> Commit {
        Commit::build()
            .sha("aa".into())
            .author_name("Eva".into())
            .author_email("eva@box".into())
            .date("2026-01-01T00:00:00Z".into())
            .subject(subject.into())
            .body(String::new())
            .done()
    }
}

#[test]
fn a_merge_is_asked_for_in_one_of_three_ways() {
    let by = |style: &str| MergeAsk::default().with_style(Some(style.into()));
    let pull = Sample::pull();
    assert_eq!(MergeAsk::default().check(&pull), Ok(MergeStyle::Merge));
    for style in ["merge", "squash", "fast-forward"] {
        assert_eq!(by(style).check(&pull).unwrap().as_str(), style);
    }
    assert_eq!(
        *by("rebase").check(&pull).unwrap_err().message(),
        "\"rebase\" is not merge, squash or fast-forward."
    );
    assert_eq!(
        by("merge").check(&Sample::closed()).unwrap_err().why(),
        Why::Bad
    );
    let mut merged = Sample::closed();
    merged.set_merged(true);
    let draft = by("merge").check(&Sample::pull().with_draft(true));
    assert_eq!(
        *draft.unwrap_err().message(),
        "The pull request is a draft. Mark it ready first."
    );
    assert_eq!(by("x").check(&merged).unwrap_err().why(), Why::Conflict);
}

#[test]
fn a_merge_is_of_the_head_the_person_saw() {
    let ask = MergeAsk::default()
        .with_head_commit_id(Some("aa".into()))
        .with_delete_branch(true);
    assert!(ask.saw("aa").is_ok());
    assert_eq!(ask.saw("bb").unwrap_err().why(), Why::Conflict);
    assert!(MergeAsk::default().saw("bb").is_ok());
    assert!(ask.drops("beans", "main"));
    assert!(!ask.drops("main", "main"));
    assert!(!MergeAsk::default().drops("beans", "main"));
}

#[test]
fn a_merge_commit_says_what_it_merges() {
    let pull = Sample::pull();
    let plain = MergeMessage::new(&pull, None);
    assert_eq!(
        plain.merge("beans"),
        "Merge pull request #7 from beans\n\nWater the beans"
    );
    assert_eq!(
        plain.squash(&[Sample::commit("Second"), Sample::commit("First")]),
        "Water the beans (#7)\n\n* First\n* Second\n"
    );
    assert_eq!(plain.squash(&[]), "Water the beans (#7)");
    let asked = |text| MergeMessage::new(&pull, Some(text));
    assert_eq!(asked("Mine").squash(&[]), "Mine");
    assert_eq!(asked(" ").squash(&[]), "Water the beans (#7)");
    assert_eq!(asked(" ").merge("beans"), " ");
}

#[test]
fn conflicts_are_named() {
    let pull = Sample::pull();
    let branches = Branches::of(&pull).unwrap();
    assert!(branches.agree(&[]).is_ok());
    assert_eq!(
        *branches
            .agree(&["a".to_string(), "b".to_string()])
            .unwrap_err()
            .message(),
        "These files conflict: a, b. Merge main into beans and push."
    );
}

#[test]
fn a_push_that_brings_the_head_into_the_base_may_have_merged_it() {
    let pull = Sample::pull();
    let ends = Ends::new(Some("aa".into()), Some("bb".into()));
    let level = ends.clone().with_head(Some("bb".into()));
    let to = |name: &str| [(name.to_string(), "x".to_string(), "y".to_string())];
    let (main, beans, tag) = (
        to("refs/heads/main"),
        to("refs/heads/beans"),
        to("refs/tags/main"),
    );
    assert!(Pushed::new(&main).touches(&pull) && Pushed::new(&beans).touches(&pull));
    assert!(!Pushed::new(&tag).touches(&pull));
    assert_eq!(
        Pushed::new(&main).may_have_merged(&pull, &ends),
        Some(("aa", "bb"))
    );
    assert_eq!(Pushed::new(&main).may_have_merged(&pull, &level), None);
    assert_eq!(Pushed::new(&beans).may_have_merged(&pull, &ends), None);
    assert!(Pushed::new(&beans).synchronises(&pull));
    assert!(!Pushed::new(&main).synchronises(&pull));
}

#[test]
fn a_pull_request_merges_when_no_file_conflicts() {
    let ends = Ends::kept(&Sample::closed()).unwrap();
    assert_eq!(ends.both(), Some(("aa", "bb")));
    assert_eq!(Ends::kept(&Sample::pull()), None);
    let mut standing = Standing::at(ends);
    assert_eq!(standing.mergeable(), None);
    standing.settle(Some(MergeTree::new("t".into(), ["a".to_string()].into())));
    assert_eq!(standing.mergeable(), Some(false));
    assert_eq!(*standing.conflicts(), ["a"]);
    standing.settle(None);
    assert_eq!(standing.mergeable(), Some(false));
    assert_eq!(standing.conflicts().len(), 0);
    standing.settle(Some(MergeTree::new("t".into(), [].into())));
    assert_eq!(standing.mergeable(), Some(true));
}
