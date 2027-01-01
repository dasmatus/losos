use super::super::{Ends, PullPage, Standing, Verdicts, Views};
use super::Sample;
use crate::records::{Permission, Review, ReviewState, User, Worktree};
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::convert::Infallible;
use serde_json::{json, Value};

impl Sample {
    pub(super) fn review(reviewer: &str, state: ReviewState, commit: &str) -> Review {
        Review::build()
            .id(1)
            .issue_id(1)
            .reviewer(reviewer.into())
            .state(state)
            .body(String::new())
            .commit_id(commit.into())
            .created("now".into())
            .done()
    }
}

impl Sample {
    fn user(login: &str) -> User {
        User::build()
            .id(1)
            .login(login.into())
            .full_name(String::new())
            .email(String::new())
            .is_admin(false)
            .created(String::new())
            .is_bot(false)
            .matrix_id(None)
            .done()
    }
}

#[test]
fn a_comment_changes_no_verdict() {
    let latest = Verdicts::latest(&[
        Sample::review("jan", ReviewState::ChangesRequested, "a"),
        Sample::review("zoe", ReviewState::Commented, "a"),
        Sample::review("jan", ReviewState::Commented, "b"),
        Sample::review("bot", ReviewState::Approved, "b"),
        Sample::review("jan", ReviewState::Approved, "c"),
    ]);
    let list = latest
        .json(&[Sample::user("zoe"), Sample::user("new")], |login| {
            Ok::<_, Infallible>(login == "bot")
        })
        .unwrap();
    assert_eq!(
        list,
        json!([
            { "login": "jan", "is_bot": false, "state": "approved", "commit_id": "c", "requested": false },
            { "login": "bot", "is_bot": true, "state": "approved", "commit_id": "b", "requested": false },
            { "login": "zoe", "is_bot": false, "state": "requested", "previous": "commented", "requested": true },
            { "login": "new", "is_bot": false, "state": "requested", "previous": null, "requested": true },
        ])
    );
}

#[test]
fn the_boxs_reviewer_carries_its_name() {
    let views = Views::new("losos-reviewer", "LosOS Reviewer");
    let bot = views.review(&Sample::review(
        "losos-reviewer",
        ReviewState::Commented,
        "a",
    ));
    assert_eq!(bot["user"]["full_name"], "LosOS Reviewer");
    let jan = views.review(&Sample::review("jan", ReviewState::Commented, "a"));
    assert_eq!(jan["user"], json!({ "login": "jan", "is_bot": false }));
}

#[test]
fn a_worktree_is_found_by_its_branch() {
    let tree = Worktree::build()
        .id(3)
        .repo_id(1)
        .owner("eva".into())
        .computer("laptop".into())
        .name("beans".into())
        .branch("beans".into())
        .head("aa".into())
        .updated("now".into())
        .done();
    let trees = [tree];
    assert_eq!(Views::worktree(&trees, Some("beans"))["id"], 3);
    assert_eq!(Views::worktree(&trees, Some("main")), Value::Null);
    assert_eq!(Views::worktree(&trees, None), Value::Null);
}

#[test]
fn a_page_keeps_the_issues_fields_first() {
    let pull = Sample::closed();
    let page = PullPage::build()
        .pull(&pull)
        .standing(Standing::at(Ends::kept(&pull).unwrap()))
        .reviewers(json!([]))
        .worktree(Value::Null)
        .auto_merge(Value::Null)
        .closes(Vec::new())
        .comments(2)
        .review_comments(1)
        .changed_files(4)
        .permission(Permission::Admin)
        .done();
    let doc = page.json(json!({ "number": 7 }));
    let keys: Vec<String> = doc
        .as_object()
        .unwrap()
        .keys()
        .map(ToString::to_string)
        .collect();
    assert_eq!(
        keys,
        [
            "number",
            "merged",
            "merged_by",
            "merged_at",
            "merge_commit_sha",
            "head",
            "base",
            "merge_base",
            "ahead_by",
            "behind_by",
            "mergeable",
            "conflicts",
            "fast_forward",
            "reviewers",
            "worktree",
            "comments",
            "review_comments",
            "changed_files",
            "can_merge",
            "permission",
            "auto_merge",
            "closes"
        ]
    );
    assert_eq!(doc["head"], json!({ "ref": "beans", "sha": "aa" }));
    // A closed one is merged by nobody.
    assert_eq!(doc["can_merge"], false);
}
