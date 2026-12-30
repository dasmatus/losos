//! Writing on a pull request: who may change what, drafts and the form.

use serde_json::{json, Value};

use super::tour::Tour;
use crate::forge::gitcmd::{FileChange, Signature};

impl Tour {
    /// Eva's public repository `notes` with bob, who may push, and dan, who
    /// may not; and its branch `fix`.
    pub(super) async fn opened(dir: &std::path::Path) -> (Tour, String) {
        let mut tour = Tour::at(dir).await;
        for login in ["eva", "bob", "dan"] {
            tour.on()
                .state()
                .store()
                .ensure_user(login, "", "")
                .unwrap();
        }
        let input = json!({ "name": "notes", "auto_init": true, "private": false });
        tour.eva("repoCreate", json!({ "input": input })).await;
        tour.notes("collaboratorSet", json!({ "login": "bob" }))
            .await;
        let sha = tour.branch();
        (tour, sha)
    }

    /// `field` as `who`, with `more` beside the repository's name.
    pub(super) async fn as_who(&mut self, who: &str, field: &str, more: Value) -> Value {
        self.by(who, field, Self::of_notes(more)).await
    }

    /// The status `field` is refused with.
    pub(super) async fn refused(&self, who: &str, field: &str, more: Value) -> Value {
        let query = self.documents().whole(field);
        let body = self.on().ask_as(who, &query, Self::of_notes(more)).await;
        body["errors"][0]["extensions"]["status"].clone()
    }

    fn of_notes(mut more: Value) -> Value {
        more["owner"] = json!("eva");
        more["repo"] = json!("notes");
        more
    }

    /// Write `text` to `path` on `branch` as someone at a computer would.
    pub(super) fn write(&self, branch: &str, path: &str, text: &str) -> String {
        let state = self.on().state();
        let dir = state.config().repo_path("eva", "notes");
        let from = state.git().commit_of(&dir, branch).unwrap();
        let change = FileChange::build()
            .path(path)
            .bytes(Some(text.as_bytes()))
            .message("Write")
            .done();
        let who = Signature::new("Eva".into(), "eva@box.local".into());
        let git = state.git();
        git.write_file(&dir, branch, from.as_deref(), &change, &who)
            .unwrap();
        git.commit_of(&dir, branch).unwrap().unwrap()
    }
}

#[actix_web::test]
async fn words_belong_to_who_wrote_them() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut tour, _) = Tour::opened(tmp.path()).await;
    let input = json!({ "title": "Plan", "head": "fix", "base": "main" });
    tour.notes("pullCreate", json!({ "input": input })).await;
    let say = json!({ "number": 1, "input": { "body": "Mine" } });
    let id = tour.as_who("dan", "repoCommentCreate", say).await["id"].clone();

    let edit = json!({ "id": id, "input": { "body": "Theirs" } });
    for other in ["bob", "eva"] {
        let status = tour.refused(other, "repoCommentEdit", edit.clone()).await;
        assert_eq!(status, 403, "{other}");
    }
    let empty = json!({ "id": id, "input": { "body": " " } });
    assert_eq!(tour.refused("dan", "repoCommentEdit", empty).await, 422);
    let gone = json!({ "id": id });
    let status = tour.refused("bob", "repoCommentDelete", gone.clone()).await;
    assert_eq!(status, 403, "bob may push, but does not run it");
    assert_eq!(tour.notes("repoCommentDelete", gone.clone()).await, true);
    assert_eq!(tour.refused("dan", "repoCommentDelete", gone).await, 404);
}

#[actix_web::test]
async fn the_answers_to_a_deleted_line_comment_stay() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut tour, _) = Tour::opened(tmp.path()).await;
    let input = json!({ "title": "Plan", "head": "fix", "base": "main" });
    tour.notes("pullCreate", json!({ "input": input })).await;
    let one = json!({ "number": 1 });
    let line = json!({ "path": "docs/plan b.md", "line": 1, "side": "new", "body": "Why?" });
    let review = json!({ "number": 1, "input": { "event": "COMMENT", "comments": [line] } });
    tour.as_who("bob", "reviewCreate", review).await;
    let first = tour.notes("lineComments", one.clone()).await[0]["id"].clone();
    for answer in ["So", "Fine"] {
        let input = json!({ "in_reply_to": first, "body": answer });
        let reply = json!({ "number": 1, "input": input });
        tour.notes("lineCommentReply", reply).await;
    }
    let done = json!({ "id": first, "input": { "resolved": true } });
    tour.as_who("bob", "lineCommentResolve", done).await;

    let theirs = json!({ "id": first, "input": { "body": "Mine" } });
    assert_eq!(tour.refused("eva", "lineCommentEdit", theirs).await, 403);
    let gone = json!({ "id": first });
    assert_eq!(tour.as_who("bob", "lineCommentDelete", gone).await, true);
    let left = tour.notes("lineComments", one.clone()).await;
    assert_eq!(left.as_array().unwrap().len(), 2, "{left}");
    assert_eq!(left[0]["in_reply_to"], Value::Null);
    assert_eq!(left[0]["resolved"], true, "the thread stays resolved");
    assert_eq!(left[1]["in_reply_to"], left[0]["id"]);
    for comment in left.as_array().unwrap() {
        let gone = json!({ "id": comment["id"] });
        tour.notes("lineCommentDelete", gone).await;
    }
    let reviews = tour.notes("reviews", one).await;
    assert_eq!(reviews, json!([]), "a review that said nothing else goes");
}

#[actix_web::test]
async fn code_owners_are_asked_once_a_draft_is_ready() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut tour, _) = Tour::opened(tmp.path()).await;
    tour.write("main", "CODEOWNERS", "* @bob\n");
    let input = json!({ "title": "Plan", "head": "fix", "base": "main", "draft": true });
    let made = tour.notes("pullCreate", json!({ "input": input })).await;
    assert_eq!(made["pull_request"]["draft"], true);
    assert_eq!(made["can_merge"], false);
    assert_eq!(made["reviewers"], json!([]), "nobody is asked of a draft");
    let merge = json!({ "number": 1, "input": {} });
    assert_eq!(tour.refused("eva", "pullMerge", merge.clone()).await, 422);
    assert_eq!(tour.refused("eva", "pullAutoMerge", merge).await, 422);

    let turn = |draft: bool| json!({ "number": 1, "input": { "draft": draft } });
    assert_eq!(tour.refused("dan", "pullEdit", turn(false)).await, 403);
    let ready = tour.notes("pullEdit", turn(false)).await;
    assert_eq!(ready["pull_request"]["draft"], false);
    assert_eq!(ready["reviewers"][0]["login"], "bob");
    assert_eq!(ready["can_merge"], true);
    let back = tour.notes("pullEdit", turn(true)).await;
    assert_eq!(back["pull_request"]["draft"], true);
}

#[actix_web::test]
async fn a_new_pull_request_starts_from_the_template() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut tour, _) = Tour::opened(tmp.path()).await;
    let spec = json!({ "spec": "main...fix" });
    let compared = tour.notes("compare", spec.clone()).await;
    assert_eq!(compared["template"], Value::Null);
    tour.write("main", "docs/pull_request_template.md", "Docs\n");
    let compared = tour.notes("compare", spec.clone()).await;
    assert_eq!(compared["template"], "Docs\n");
    let first = ".github/PULL_REQUEST_TEMPLATE.md";
    tour.write("main", first, "## What\r\n");
    let compared = tour.notes("compare", spec).await;
    assert_eq!(compared["template"], "## What\n");
}

#[actix_web::test]
async fn labels_and_people_are_for_those_who_may_push() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut tour, _) = Tour::opened(tmp.path()).await;
    let input = json!({ "title": "Plan", "head": "fix", "base": "main" });
    let made = json!({ "input": input });
    tour.notes("pullCreate", made).await;
    let labels = json!({ "number": 1, "input": { "labels": ["Docs", "docs"] } });
    assert_eq!(tour.refused("dan", "pullLabels", labels.clone()).await, 403);
    let pull = tour.as_who("bob", "pullLabels", labels).await;
    assert_eq!(pull["labels"].as_array().unwrap().len(), 1, "{pull}");
    let nobody = json!({ "number": 1, "input": { "assignees": ["nobody"] } });
    assert_eq!(tour.refused("bob", "pullAssignees", nobody).await, 422);
    let none = json!({ "number": 1, "input": { "labels": [] } });
    let pull = tour.as_who("bob", "pullLabels", none).await;
    assert_eq!(pull["labels"], json!([]));
}
