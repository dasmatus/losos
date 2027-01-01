use super::super::{EditPull, Verdicts, Why};
use super::Sample;
use crate::records::{Permission, ReviewState};

#[test]
fn nobody_changes_the_words_of_another() {
    let admin = Sample::who("matus", Permission::Admin);
    assert_eq!(admin.edit_words("eva").unwrap_err().why(), Why::Forbidden);
    assert!(Sample::who("eva", Permission::Read)
        .edit_words("eva")
        .is_ok());
}

#[test]
fn a_comment_is_deleted_by_its_writer_or_an_administrator() {
    let may = |login, permission| Sample::who(login, permission).delete_words("eva");
    assert!(may("eva", Permission::Read).is_ok());
    assert!(may("matus", Permission::Admin).is_ok());
    assert_eq!(
        may("jan", Permission::Write).unwrap_err().why(),
        Why::Forbidden
    );
}

#[test]
fn only_people_who_may_push_sort_pull_requests() {
    assert!(Sample::who("jan", Permission::Write).sort().is_ok());
    assert!(Sample::who("eva", Permission::Read).sort().is_err());
}

#[test]
fn a_pull_request_becomes_a_draft_once() {
    let to = |draft| EditPull::default().with_draft(Some(draft));
    let (ready, draft) = (Sample::pull(), Sample::pull().with_draft(true));
    assert_eq!(to(true).new_draft(&ready), Some(true));
    assert_eq!(to(true).new_draft(&draft), None);
    assert_eq!(to(false).new_draft(&draft), Some(false));
    assert_eq!(EditPull::default().new_draft(&draft), None);
}

#[test]
fn who_asked_for_changes_has_to_change_their_mind() {
    let changes = Sample::review("jan", ReviewState::ChangesRequested, "a");
    let said = |state| [changes.clone(), Sample::review("jan", state, "b")];
    let wants = |state| Verdicts::latest(&said(state)).want_changes();
    assert!(wants(ReviewState::Commented));
    assert!(!wants(ReviewState::Approved));
}
