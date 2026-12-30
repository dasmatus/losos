//! Pull requests that merge by themselves.

use serde_json::{json, Value};

use super::tour::Tour;
use crate::forge::gitcmd::Ref;
use crate::forge::transport::pushed;

impl Tour {
    async fn plan(&mut self) {
        let input = json!({ "title": "Plan", "head": "fix", "base": "main" });
        self.notes("pullCreate", json!({ "input": input })).await;
    }

    async fn check(&mut self, sha: &str, state: &str) {
        let input = json!({ "state": state, "context": "ci" });
        let check = json!({ "sha": sha, "input": input });
        self.notes("checkSet", check).await;
    }

    async fn auto(&mut self, who: &str) -> Value {
        let on = json!({ "number": 1, "input": { "style": "merge" } });
        self.as_who(who, "pullAutoMerge", on).await
    }

    async fn first(&mut self) -> Value {
        self.notes("pull", json!({ "number": 1 })).await
    }

    fn refs(&self) -> Vec<Ref> {
        let state = self.on().state();
        let dir = state.config().repo_path("eva", "notes");
        state.git().refs(&dir).unwrap()
    }

    /// `who` pushes `text` to the branch `fix`.
    fn push(&self, who: &str, text: &str) -> String {
        let before = self.refs();
        let sha = self.write("fix", "docs/more.md", text);
        let state = self.on().state();
        let repo = state.store().repo("eva", "notes").unwrap().unwrap();
        let dir = state.config().repo_path("eva", "notes");
        let who = state.store().user(who).unwrap().unwrap();
        pushed(state, &repo, &dir, &before, Some(&who), &[]);
        sha
    }
}

#[actix_web::test]
async fn without_checks_it_merges_at_once() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut tour, _) = Tour::opened(tmp.path()).await;
    tour.plan().await;
    let on = json!({ "number": 1, "input": {} });
    assert_eq!(tour.refused("dan", "pullAutoMerge", on).await, 403);
    let pull = tour.auto("bob").await;
    assert_eq!(pull["merged"], true, "{pull}");
    assert_eq!(pull["merged_by"]["login"], "bob");
    assert_eq!(pull["auto_merge"], Value::Null);
}

#[actix_web::test]
async fn it_waits_until_every_check_has_passed() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut tour, sha) = Tour::opened(tmp.path()).await;
    tour.plan().await;
    tour.check(&sha, "pending").await;
    let pull = tour.auto("bob").await;
    assert_eq!(pull["auto_merge"]["user"]["login"], "bob");
    assert_eq!(pull["auto_merge"]["waits_for"], "checks");
    for state in ["cancelled", "failure"] {
        tour.check(&sha, state).await;
        assert_eq!(tour.first().await["merged"], false, "{state}");
    }
    tour.check(&sha, "success").await;
    let pull = tour.first().await;
    assert_eq!(pull["merged"], true);
    assert_eq!(pull["merged_by"]["login"], "bob");
}

#[actix_web::test]
async fn a_reviewer_who_asks_for_changes_holds_it() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut tour, _) = Tour::opened(tmp.path()).await;
    tour.plan().await;
    let say = |event: &str| json!({ "number": 1, "input": { "event": event, "body": "x" } });
    tour.as_who("bob", "reviewCreate", say("REQUEST_CHANGES"))
        .await;
    let pull = tour.auto("eva").await;
    assert_eq!(pull["auto_merge"]["waits_for"], "changes");
    tour.as_who("bob", "reviewCreate", say("APPROVE")).await;
    assert_eq!(tour.first().await["merged"], true);
}

#[actix_web::test]
async fn a_push_is_merged_only_after_checks_of_its_own() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut tour, sha) = Tour::opened(tmp.path()).await;
    tour.plan().await;
    tour.check(&sha, "pending").await;
    tour.auto("bob").await;
    let next = tour.push("eva", "More\n");
    tour.check(&sha, "success").await;
    let pull = tour.first().await;
    assert_eq!(pull["merged"], false, "the old commit's check is no use");
    assert_eq!(pull["auto_merge"]["waits_for"], "checks", "{pull}");
    tour.check(&next, "success").await;
    assert_eq!(tour.first().await["merged"], true);
}

#[actix_web::test]
async fn it_is_turned_off_by_a_stranger_another_base_and_lost_rights() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut tour, sha) = Tour::opened(tmp.path()).await;
    tour.plan().await;
    tour.check(&sha, "pending").await;

    tour.auto("bob").await;
    let sha = tour.push("dan", "Hidden\n");
    assert_eq!(tour.first().await["auto_merge"], Value::Null);

    tour.check(&sha, "pending").await;
    tour.auto("bob").await;
    tour.write("other", "README.md", "Other\n");
    let base = json!({ "number": 1, "input": { "base": "other" } });
    let pull = tour.notes("pullEdit", base).await;
    assert_eq!(pull["auto_merge"], Value::Null);

    let base = json!({ "number": 1, "input": { "base": "main" } });
    tour.notes("pullEdit", base).await;
    tour.auto("bob").await;
    let bob = json!({ "login": "bob" });
    tour.notes("collaboratorRemove", bob).await;
    tour.check(&sha, "success").await;
    let pull = tour.first().await;
    assert_eq!(pull["merged"], false, "bob may no longer merge");
    assert_eq!(pull["auto_merge"], Value::Null);
}

#[actix_web::test]
async fn what_waits_on_the_same_base_goes_on_after_a_merge() {
    let tmp = tempfile::tempdir().unwrap();
    let (mut tour, sha) = Tour::opened(tmp.path()).await;
    tour.plan().await;
    let state = tour.on().state().clone();
    let dir = state.config().repo_path("eva", "notes");
    state.git().run(&dir, &["branch", "top", "fix"]).unwrap();
    let top = tour.write("top", "docs/top.md", "Top\n");
    let input = json!({ "title": "Top", "head": "top", "base": "fix" });
    tour.notes("pullCreate", json!({ "input": input })).await;
    tour.check(&sha, "pending").await;
    tour.check(&top, "success").await;
    tour.auto("bob").await;
    let merge = json!({ "number": 2, "input": {} });
    tour.notes("pullMerge", merge).await;
    let pull = tour.first().await;
    assert_eq!(pull["auto_merge"]["waits_for"], "checks", "{pull}");
    let head = pull["head"]["sha"].as_str().unwrap().to_string();
    assert_ne!(head, sha);
    tour.check(&head, "success").await;
    assert_eq!(tour.first().await["merged"], true);
}
