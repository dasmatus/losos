//! Every answer has what the schema promises: a box with something of each
//! kind is asked for all of it.

use std::collections::BTreeSet;

use serde_json::{json, Value};

use super::tour::Tour;

impl Tour {
    async fn accounts(&mut self) {
        for who in ["eva", "bob"] {
            let variables = json!({ "login": who, "input": { "full_name": who } });
            self.by("", "adminAccountEnsure", variables).await;
        }
        self.eva("me", json!({})).await;
        self.eva("account", json!({ "login": "bob" })).await;
        self.by("", "adminAccounts", json!({})).await;
        let token = json!({ "name": "pc", "scopes": ["read:repository"] });
        let made = self.eva("tokenCreate", json!({ "input": token })).await;
        self.eva("myTokens", json!({})).await;
        let id = made["id"].to_string();
        assert_eq!(self.eva("tokenDelete", json!({ "id": id })).await, true);
        let of_bob = json!({ "login": "bob", "input": token });
        self.by("", "adminTokenCreate", of_bob).await;
        let gone = json!({ "login": "bob", "name": "pc" });
        assert_eq!(self.by("", "adminTokenDelete", gone).await, true);
    }

    async fn repository(&mut self) {
        let ensured = json!({ "login": "eva", "repo": "bare", "input": {} });
        self.by("", "adminRepoEnsure", ensured).await;
        let empty = json!({ "owner": "eva", "repo": "bare" });
        assert_eq!(self.eva("rootFolder", empty.clone()).await["type"], "dir");
        assert_eq!(self.eva("repoDelete", empty).await, true);
        let input = json!({ "name": "notes", "auto_init": true });
        self.eva("repoCreate", json!({ "input": input })).await;
        let edit = json!({ "input": { "description": "Notes" } });
        self.notes("repoEdit", edit).await;
        for field in ["myRepos", "repoSearch"] {
            self.eva(field, json!({})).await;
        }
        self.eva("accountRepos", json!({ "login": "eva" })).await;
        self.notes("collaboratorSet", json!({ "login": "bob" }))
            .await;
        let people = self.notes("collaborators", json!({})).await;
        assert_eq!(people[0]["permission"], "write");
        let sha = self.branch();
        for field in ["repo", "branches", "commits", "rootFolder", "readme"] {
            self.notes(field, json!({})).await;
        }
        let one = json!({ "sha": sha, "ref": "fix" });
        self.notes("commit", one).await;
        let file = json!({ "path": "docs/plan b.md", "ref": "fix" });
        let file = self.notes("contents", file).await;
        assert_eq!(file["text"], "one\ntwo\n");
        let top = self.notes("rootFolder", json!({ "ref": "fix" })).await;
        let docs = json!({ "name": "docs", "type": "dir", "size": null });
        let entries = top["entries"].as_array().unwrap();
        assert!(entries
            .iter()
            .any(|e| docs.as_object().unwrap().iter().all(|(k, v)| &e[k] == v)));
        let check = json!({ "state": "success", "context": "ci" });
        let check = json!({ "sha": sha, "input": check });
        self.notes("checkSet", check).await;
        self.notes("checks", json!({ "sha": sha })).await;
        let mark = json!({ "input": { "name": "w", "branch": "fix" } });
        let mark = self.notes("worktreeMark", mark).await;
        self.notes("worktrees", json!({})).await;
        self.pull(&sha).await;
        self.back().await;
        let mark = json!({ "id": mark["id"] });
        self.notes("worktreeForget", mark).await;
        let bob = json!({ "login": "bob" });
        self.notes("collaboratorRemove", bob).await;
    }

    /// `main` goes back to its first commit.
    async fn back(&mut self) {
        let log = self.notes("commits", json!({})).await;
        let log = log.as_array().unwrap();
        let input = json!({ "branch": "main", "head_commit_id": log[0]["sha"] });
        // Commits of one second are listed in either order.
        let is_first = |one: &&Value| one["subject"] == "Initial commit";
        let first = log.iter().find(is_first).unwrap();
        let back = json!({ "sha": first["sha"], "input": input });
        self.notes("commitRestore", back).await;
    }

    async fn pull(&mut self, sha: &str) {
        self.notes("compare", json!({ "spec": "main...fix" })).await;
        let input = json!({ "title": "Plan", "head": "fix", "base": "main" });
        let made = self.notes("pullCreate", json!({ "input": input })).await;
        let number = made["number"].clone();
        let one = json!({ "number": number });
        let with = |input: Value| json!({ "number": number, "input": input });
        self.notes("pullEdit", with(json!({ "body": "x" }))).await;
        let ask = with(json!({ "reviewers": ["bob"] }));
        self.notes("reviewersRequest", ask.clone()).await;
        let drop = json!({ "number": number, "login": "bob" });
        self.notes("reviewerDrop", drop).await;
        self.notes("reviewersRequest", ask).await;
        let line = json!({ "path": "docs/plan b.md", "line": 1, "side": "new", "body": "Why?" });
        let mut review =
            with(json!({ "event": "REQUEST_CHANGES", "body": "No", "comments": [line] }));
        review["owner"] = json!("eva");
        review["repo"] = json!("notes");
        self.by("bob", "reviewCreate", review).await;
        self.notes("reviews", one.clone()).await;
        let lines = self.notes("lineComments", one.clone()).await;
        let reply = json!({ "in_reply_to": lines[0]["id"], "body": "So" });
        self.notes("lineCommentReply", with(reply)).await;
        let done = json!({ "id": lines[0]["id"], "input": { "resolved": true } });
        self.notes("lineCommentResolve", done).await;
        self.notes("repoCommentCreate", with(json!({ "body": "Hi" })))
            .await;
        let singles = [
            "pull",
            "pullStack",
            "pullCommits",
            "pullFiles",
            "repoIssue",
            "repoComments",
            "aiReview",
        ];
        for field in singles {
            self.notes(field, one.clone()).await;
        }
        for field in [
            "pulls",
            "pullCounts",
            "repoIssues",
            "repoLabels",
            "aiReviewSetting",
        ] {
            self.notes(field, json!({})).await;
        }
        let off = json!({ "input": { "enabled": false } });
        self.notes("aiReviewSet", off).await;
        self.talk(&number, &lines[0]["id"], sha).await;
        let merge = with(json!({ "style": "merge", "head_commit_id": sha }));
        let merged = self.notes("pullMerge", merge).await;
        assert_eq!(merged["merged"], true);
        assert!(merged["sha"].is_string());
    }

    async fn wiki(&mut self) {
        for page in ["Home", "_Sidebar", "_Footer", "Guides/Getting-started"] {
            let save = json!({ "page": page, "input": { "text": "# Hello plan" } });
            self.notes("wikiPageSave", save).await;
        }
        self.notes("wiki", json!({})).await;
        let hits = self.notes("wikiSearch", json!({ "q": "plan" })).await;
        assert!(hits["hits"][0]["line"].is_number());
        self.eva("wikis", json!({ "q": "plan" })).await;
        let guide = json!({ "page": "Guides/Getting-started" });
        let read = self.notes("wikiPage", guide.clone()).await;
        assert_eq!(read["footer_page"], "_Footer");
        let mut stale = guide;
        stale["owner"] = json!("eva");
        stale["repo"] = json!("notes");
        stale["sha"] = json!("0000");
        let query = self.documents().whole("wikiPageDelete");
        let kept = self.on().ask_as("eva", &query, stale.clone()).await;
        assert_eq!(kept["errors"][0]["extensions"]["status"], 409);
        stale["sha"] = read["sha"].clone();
        assert_eq!(self.eva("wikiPageDelete", stale).await, true);
    }
}

#[actix_web::test]
async fn nothing_the_schema_promises_is_missing() {
    let tmp = tempfile::tempdir().unwrap();
    let mut tour = Tour::at(tmp.path()).await;
    tour.accounts().await;
    tour.repository().await;
    tour.wiki().await;
    let cycle = tour.project().await;
    tour.issues(&cycle).await;
    tour.views().await;
    let mut every: BTreeSet<_> = tour.documents().roots("Query").into_iter().collect();
    every.extend(tour.documents().roots("Mutation"));
    // The model is not here to be asked.
    tour.asked_mut().insert("issueAi".to_string());
    // The `import_*_tests` have sites to ask.
    for import in ["repoImport", "repoImportFind", "repoImportMany"] {
        tour.asked_mut().insert(import.to_string());
    }
    assert_eq!(*tour.asked(), every);
}
