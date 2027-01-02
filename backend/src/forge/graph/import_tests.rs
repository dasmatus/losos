//! Importing a repository from GitHub.

use super::import_site::Site;
use super::tour::Tour;
use serde_json::{json, Value};
use std::time::Duration;

/// The repository once its import has ended.
pub(super) async fn ended(tour: &mut Tour) -> Value {
    for _ in 0..200 {
        let repo = tour
            .eva("repo", json!({ "owner": "eva", "repo": "garden" }))
            .await;
        if matches!(repo["importing"]["phase"].as_str(), None | Some("failed")) {
            return repo;
        }
        actix_web::rt::time::sleep(Duration::from_millis(50)).await;
    }
    panic!("the import never ended");
}

/// The issue `number` with its comments.
pub(super) async fn issue(tour: &mut Tour, number: i64) -> Value {
    let project = tour.eva("repoProject", garden(&json!({}))).await;
    let key = format!("{}-{number}", project["key"].as_str().unwrap());
    tour.eva("trackerIssue", json!({ "key": key })).await
}

pub(super) fn garden(more: &Value) -> Value {
    let mut all = json!({ "owner": "eva", "repo": "garden" });
    all.as_object_mut()
        .unwrap()
        .extend(more.as_object().unwrap().clone());
    all
}

#[actix_web::test]
async fn everything_comes_over_as_it_was() {
    let tmp = tempfile::tempdir().unwrap();
    let site = Site::at(tmp.path());
    site.fill();
    let mut tour = Tour::at(tmp.path()).await;
    let token = "ghp_0123456789abcdefghij";
    let input = json!({ "address": "https://github.com/octo/garden", "token": token });
    let made = tour.eva("repoImport", json!({ "input": input })).await;
    assert_eq!(made["description"], "Beds");
    assert_eq!(made["importing"]["source"], "octo/garden");
    let repo = ended(&mut tour).await;
    assert_eq!(repo["importing"], Value::Null);
    assert_eq!(
        (&repo["empty"], &repo["visibility"]),
        (&json!(false), &json!("private"))
    );

    let merged = tour.eva("pull", garden(&json!({ "number": 2 }))).await;
    assert_eq!(merged["user"]["login"], "octocat@github");
    assert_eq!(merged["merged"], true);
    assert_eq!(merged["merged_at"], "2026-01-04T00:00:00Z");
    assert_eq!(merged["created_at"], "2026-01-02T00:00:00Z");
    for number in [2, 3] {
        let files = garden(&json!({ "number": number }));
        let files = tour.eva("pullFiles", files).await;
        assert_eq!(files[0]["filename"], "early", "{number}: {files}");
    }

    let open = tour.eva("pull", garden(&json!({ "number": 5 }))).await;
    assert_eq!(
        (&open["head"]["ref"], &open["mergeable"]),
        (&json!("pull/5"), &json!(true))
    );
    assert_eq!(open["reviewers"][0]["state"], "approved");
    assert_eq!(open["labels"][0]["name"], "pest");
    let lines = tour
        .eva("lineComments", garden(&json!({ "number": 5 })))
        .await;
    assert_eq!(lines[1]["in_reply_to"], lines[0]["id"], "{lines}");
    assert_eq!(lines[0]["created_at"], "2026-01-03T00:00:00Z");
    let checks = tour
        .eva("checks", garden(&json!({ "sha": site.commit("fork") })))
        .await;
    assert_eq!(checks["statuses"].as_array().unwrap().len(), 2);

    let issue = issue(&mut tour, 1).await;
    assert_eq!(issue["title"], "Slugs");
    assert_eq!(issue["comments"][0]["body"], "Beer traps.");
    let next = json!({ "input": { "title": "Again", "head": "early", "base": "main" } });
    let next = tour.eva("pullCreate", garden(&next)).await;
    let listed = json!({ "state": "all", "type": "issues" });
    let listed = tour.eva("repoIssues", garden(&listed)).await;
    let numbers = listed.as_array().unwrap().iter().map(|one| &one["number"]);
    assert_eq!(
        (&next["number"], numbers.count()),
        (&json!(6), 1),
        "{listed}"
    );
    let settings = std::fs::read_to_string(tmp.path().join("api.settings")).unwrap();
    assert!(settings.contains(token));
    let database = std::fs::read(tmp.path().join("git.db")).unwrap();
    let kept = database
        .windows(token.len())
        .any(|part| part == token.as_bytes());
    assert!(!kept, "the token is not kept");
}

#[actix_web::test]
async fn what_stops_it_is_said() {
    let tmp = tempfile::tempdir().unwrap();
    let site = Site::at(tmp.path());
    let mut tour = Tour::at(tmp.path()).await;
    let ask = "mutation($input: RepoImportInput!) { repoImport(input: $input) { name } }";
    let input = json!({ "input": { "address": "octo/garden" } });
    let refused = tour.on().ask_as("eva", ask, input.clone()).await;
    let words = refused["errors"][0]["message"].as_str().unwrap();
    assert!(
        words.contains("GitHub has nothing at that address"),
        "{words}"
    );

    site.fill();
    std::fs::remove_dir_all(tmp.path().join("github")).unwrap();
    let made = tour.on().ask_as("eva", ask, input).await;
    assert_eq!(made["data"]["repoImport"]["name"], "garden");
    let repo = ended(&mut tour).await;
    assert_eq!(repo["importing"]["trouble"], "network");
}

#[actix_web::test]
async fn one_answer_that_never_came_does_not_stop_it() {
    let tmp = tempfile::tempdir().unwrap();
    let site = Site::at(tmp.path());
    site.fill();
    site.fall_silent();
    let mut tour = Tour::at(tmp.path()).await;
    let input = json!({ "input": { "address": "octo/garden" } });
    tour.eva("repoImport", input).await;
    let repo = ended(&mut tour).await;
    assert_eq!(repo["importing"], Value::Null, "{repo}");
    assert!(
        !tmp.path().join("api.silent").exists(),
        "it was silent once"
    );
}
