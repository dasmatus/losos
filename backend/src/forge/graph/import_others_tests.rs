//! Importing a repository from GitLab, a Forgejo, Bitbucket and plain git.

use super::import_site::Site;
use super::import_tests::{ended, garden, issue};
use super::tour::Tour;
use serde_json::{json, Value};

/// `address` brought over, and the box it is on.
async fn brought(dir: &std::path::Path, address: &str, fill: fn(&Site)) -> (Tour, Site, Value) {
    let site = Site::at(dir);
    fill(&site);
    let mut tour = Tour::at(dir).await;
    let input = json!({ "address": address, "token": "glpat-0123456789abcdefghij" });
    let made = tour.eva("repoImport", json!({ "input": input })).await;
    let repo = ended(&mut tour).await;
    assert_eq!(repo["importing"], Value::Null, "{repo}");
    assert_eq!(repo["default_branch"], "main");
    (tour, site, made)
}

#[actix_web::test]
async fn gitlab_brings_issues_and_merge_requests() {
    let tmp = tempfile::tempdir().unwrap();
    let address = "https://gitlab.com/octo/garden/-/issues";
    let (mut tour, site, made) = brought(tmp.path(), address, Site::fill_gitlab).await;
    assert_eq!(made["importing"]["site"], "GitLab");
    let listed = json!({ "state": "all", "type": "issues" });
    let issues = tour.eva("repoIssues", garden(&listed)).await;
    assert_eq!(issues.as_array().unwrap().len(), 1, "{issues}");
    assert_eq!(issues[0]["user"]["login"], "octocat@gitlab");
    let talk = issue(&mut tour, 1).await["comments"].clone();
    assert_eq!(talk.as_array().unwrap().len(), 1, "{talk}");
    assert_eq!(talk[0]["body"], "Beer traps.");

    let pull = tour.eva("pull", garden(&json!({ "number": 11 }))).await;
    assert_eq!(pull["title"], "Water less");
    assert_eq!(pull["created_at"], "2026-01-02T00:00:00Z");
    assert_eq!(pull["reviewers"][0]["state"], "approved");
    let lines = garden(&json!({ "number": 11 }));
    let lines = tour.eva("lineComments", lines).await;
    assert_eq!(lines[1]["in_reply_to"], lines[0]["id"], "{lines}");
    let checks = garden(&json!({ "sha": site.commit("fork") }));
    let checks = tour.eva("checks", checks).await;
    assert_eq!(checks["statuses"][0]["context"], "test");
}

#[actix_web::test]
async fn a_forgejo_is_known_by_its_answers() {
    let tmp = tempfile::tempdir().unwrap();
    let address = "https://git.example.org/octo/garden";
    let (mut tour, site, made) = brought(tmp.path(), address, Site::fill_forgejo).await;
    assert_eq!(made["importing"]["source"], "git.example.org/octo/garden");
    let talk = issue(&mut tour, 1).await["comments"].clone();
    assert_eq!(talk[0]["body"], "Beer traps.", "{talk}");
    assert_eq!(talk[0]["author"], "octocat@git.example.org");
    let pull = tour.eva("pull", garden(&json!({ "number": 2 }))).await;
    assert_eq!(pull["head"]["ref"], "early");
    let checks = garden(&json!({ "sha": site.commit("early") }));
    let checks = tour.eva("checks", checks).await;
    let link = &checks["statuses"][0]["targetUrl"];
    assert_eq!(link, "https://git.example.org/octo/garden/actions/runs/1");
}

#[actix_web::test]
async fn bitbucket_brings_pull_requests() {
    let tmp = tempfile::tempdir().unwrap();
    let address = "https://bitbucket.org/octo/garden/src/main/";
    let (mut tour, _, _) = brought(tmp.path(), address, Site::fill_bitbucket).await;
    let pull = tour.eva("pull", garden(&json!({ "number": 1 }))).await;
    assert_eq!(pull["merged"], true);
    assert_eq!(pull["user"]["login"], "octocat@bitbucket");
    let files = garden(&json!({ "number": 1 }));
    let files = tour.eva("pullFiles", files).await;
    assert_eq!(files[0]["filename"], "early", "{files}");
}

#[actix_web::test]
async fn any_git_server_hands_over_its_code() {
    let tmp = tempfile::tempdir().unwrap();
    let refs = |site: &Site| {
        let said = "001e# service=git-upload-pack\n0000014e HEAD\0symref=HEAD:refs/heads/main agent=git/2\n";
        let at = "git.example.org/octo/garden.git/info/refs?service=git-upload-pack";
        site.answers(at, said);
    };
    let address = "https://git.example.org/octo/garden.git";
    let (mut tour, site, _) = brought(tmp.path(), address, refs).await;
    let branches = tour.eva("branches", garden(&json!({}))).await;
    assert_eq!(branches.as_array().unwrap().len(), 2, "{branches}");
    let settings = std::fs::read_to_string(tmp.path().join("api.settings")).unwrap();
    assert!(settings.contains("oauth2:glpat") && !site.commit("main").is_empty());
}
