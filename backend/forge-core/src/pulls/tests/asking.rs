use super::super::{Branches, EditPull, NewPull, Turn, Why};
use super::Sample;
use crate::records::Permission;
use alloc::string::{String, ToString};

impl NewPull {
    fn sample(title: &str, head: &str, base: &str) -> NewPull {
        NewPull {
            title: title.into(),
            body: String::new(),
            head: head.into(),
            base: base.into(),
        }
    }
}

#[test]
fn a_new_pull_request_has_a_title_and_two_branches() {
    let said = |new: NewPull| new.check().unwrap_err().message;
    assert_eq!(NewPull::sample(" Fix ", "a", "b").check(), Ok("Fix"));
    assert_eq!(
        said(NewPull::sample(" ", "a", "b")),
        "A pull request needs a title."
    );
    assert_eq!(
        said(NewPull::sample("Fix", "a", "a")),
        "The two branches are the same branch."
    );
    assert_eq!(
        said(NewPull::sample("Fix", "-x", "b")),
        "\"-x\" is not a branch name git accepts"
    );
}

#[test]
fn the_same_two_branches_are_asked_for_once() {
    let open = [Sample::pull()];
    let again = NewPull::sample("Fix", "beans", "main").is_first(&open);
    let refused = again.unwrap_err();
    assert_eq!(refused.why, Why::Conflict);
    assert_eq!(refused.message, "Pull request #7 already asks for this.");
    assert!(NewPull::sample("Fix", "beans", "next")
        .is_first(&open)
        .is_ok());
}

#[test]
fn an_edit_is_its_authors_or_a_pushers() {
    let edit = EditPull::default();
    let pull = Sample::pull();
    assert!(edit
        .check(&pull, Sample::who("eva", Permission::Read))
        .is_ok());
    assert!(edit
        .check(&pull, Sample::who("jan", Permission::Write))
        .is_ok());
    let refused = edit.check(&pull, Sample::who("jan", Permission::Read));
    assert_eq!(refused.unwrap_err().why, Why::Forbidden);
    let empty = EditPull {
        title: Some(" ".into()),
        ..EditPull::default()
    };
    assert_eq!(
        empty
            .check(&pull, Sample::who("eva", Permission::Read))
            .unwrap_err()
            .message,
        "A pull request needs a title."
    );
    let mut merged = Sample::closed();
    merged.merged = true;
    assert_eq!(
        edit.check(&merged, Sample::who("eva", Permission::Read))
            .unwrap_err()
            .message,
        "The pull request is merged."
    );
}

#[test]
fn a_pull_request_turns_only_when_it_is_not_that_way_already() {
    let to = |state: &str| EditPull {
        state: Some(state.into()),
        ..EditPull::default()
    };
    let (open, closed) = (Sample::pull(), Sample::closed());
    assert_eq!(to("closed").turn(&open), Ok(Some(Turn::Close)));
    assert_eq!(to("closed").turn(&closed), Ok(None));
    assert_eq!(to("open").turn(&closed), Ok(Some(Turn::Reopen)));
    assert_eq!(to("open").turn(&open), Ok(None));
    assert_eq!(EditPull::default().turn(&open), Ok(None));
    assert_eq!(
        to("gone").turn(&open).unwrap_err().message,
        "\"gone\" is not open or closed."
    );
}

#[test]
fn a_new_base_is_a_branch_it_does_not_come_from() {
    let onto = |base: &str| EditPull {
        base: Some(base.into()),
        ..EditPull::default()
    };
    assert_eq!(onto("next").new_base(), Ok(Some("next")));
    assert_eq!(EditPull::default().new_base(), Ok(None));
    assert!(onto("a..b").new_base().is_err());
    assert!(EditPull::goes_into(&Sample::pull(), "beans").is_err());
    assert!(EditPull::goes_into(&Sample::pull(), "next").is_ok());
}

#[test]
fn a_comparison_names_two_branches() {
    let pair = Branches::compared("main...beans").unwrap();
    assert_eq!((pair.base, pair.head), ("main", "beans"));
    assert_eq!(
        Branches::compared("main").unwrap_err().to_string(),
        "Compare two branches as base...head."
    );
    assert!(Branches::compared("main...").is_err());
}
