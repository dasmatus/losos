use super::super::{NewReview, Refusal, ReviewerRefusal, Why};
use super::Sample;
use crate::git::FileDiff;
use crate::records::{LineComment, Permission, ReviewState, Side};
use alloc::string::{String, ToString};
use alloc::vec::Vec;

impl NewReview {
    fn sample(event: &str, body: &str) -> NewReview {
        NewReview::build()
            .event(event.into())
            .body(body.into())
            .commit_id(None)
            .comments(Vec::new())
            .done()
    }
}

#[test]
fn a_verdict_is_somebody_elses() {
    let pull = Sample::pull();
    let said = |event, body, login| NewReview::sample(event, body).check(&pull, login);
    assert_eq!(said("APPROVE", "", "jan"), Ok(ReviewState::Approved));
    assert_eq!(
        said("REQUEST_CHANGES", "More water", "jan"),
        Ok(ReviewState::ChangesRequested)
    );
    assert_eq!(said("COMMENT", "Nice", "eva"), Ok(ReviewState::Commented));
    let refused = |event, body, login| said(event, body, login).unwrap_err().into_message();
    assert!(refused("APPROVE", "", "eva").starts_with("You cannot approve"));
    assert_eq!(
        refused("REQUEST_CHANGES", " ", "jan"),
        "Say what should change."
    );
    assert_eq!(
        refused("COMMENT", "", "jan"),
        "A review of only comments needs a comment."
    );
    assert_eq!(
        refused("OK", "", "jan"),
        "\"OK\" is not APPROVE, REQUEST_CHANGES or COMMENT."
    );
    assert_eq!(
        NewReview::sample("APPROVE", "")
            .check(&Sample::closed(), "jan")
            .unwrap_err(),
        Refusal::closed()
    );
}

#[test]
fn a_review_judges_the_head_it_saw() {
    let mut review = NewReview::sample("APPROVE", "");
    assert!(review.saw("bb").is_ok());
    review.set_commit_id(Some("aa".into()));
    assert!(review.saw("aa").is_ok());
    assert_eq!(review.saw("bb").unwrap_err().why(), Why::Conflict);
}

#[test]
fn line_comments_sit_on_the_diff() {
    let files = [FileDiff::build()
        .path("a.txt".into())
        .old_path(None)
        .status("added")
        .additions(1)
        .deletions(0)
        .binary(false)
        .patch(Some("@@ -0,0 +1 @@\n+one\n".into()))
        .too_large(false)
        .same_content(false)
        .mode_change(None)
        .done()];
    let review = |comments: &str| -> NewReview {
        serde_json::from_str(&alloc::format!(
            r#"{{"event":"COMMENT","comments":[{comments}]}}"#
        ))
        .unwrap()
    };
    let lines = review(r#"{"path":"a.txt","line":1,"body":"Why?"}"#)
        .lines(&files)
        .unwrap();
    assert_eq!((lines[0].side(), lines[0].line()), (Side::New, 1));
    let refused = |comment: &str| review(comment).lines(&files).unwrap_err().into_message();
    assert_eq!(
        refused(r#"{"path":"a.txt","line":2,"body":"Why?"}"#),
        "Line 2 of a.txt is not in the diff."
    );
    assert_eq!(
        refused(r#"{"path":"a.txt","line":1,"side":"left","body":"Why?"}"#),
        "\"left\" is not old or new."
    );
    assert_eq!(
        refused(r#"{"path":"a.txt","line":1,"body":" "}"#),
        "A line comment is empty."
    );
}

#[test]
fn who_may_ask_drop_and_resolve() {
    let pull = Sample::pull();
    let jan = Sample::who("jan", Permission::Read);
    assert!(jan.ask_reviews(&pull).is_err());
    assert!(jan.drop_request(&pull, "Jan").is_ok());
    assert!(jan.drop_request(&pull, "zoe").is_err());
    assert!(Sample::who("eva", Permission::Read)
        .ask_reviews(&pull)
        .is_ok());
    let mut comment = LineComment::build()
        .id(1)
        .issue_id(1)
        .review_id(None)
        .reply_to(None)
        .poster("jan".into())
        .path("a.txt".into())
        .line(1)
        .side(Side::New)
        .commit_id("aa".into())
        .body("Why?".into())
        .resolved(false)
        .resolved_by(None)
        .created(String::new())
        .edited(None)
        .done();
    assert!(jan.resolve(&pull, &comment).is_ok());
    comment.set_poster("zoe".into());
    assert_eq!(
        jan.resolve(&pull, &comment).unwrap_err().why(),
        Why::Forbidden
    );
    assert!(Sample::who("jan", Permission::Write)
        .resolve(&pull, &comment)
        .is_ok());
}

#[test]
fn a_reviewer_who_cannot_be_asked_is_named() {
    let refusal = Refusal::from(ReviewerRefusal::CannotSee("zoe"));
    assert_eq!(refusal.why(), Why::Bad);
    assert_eq!(refusal.to_string(), "zoe cannot see this repository.");
}
