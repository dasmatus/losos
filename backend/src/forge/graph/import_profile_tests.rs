//! Importing all a person or an organisation has.

use super::import_site::Site;
use super::import_tests::ended;
use super::tour::Tour;
use serde_json::{json, Value};

/// An organisation with a garden, a private shed and a fork.
fn organisation(site: &Site) {
    site.fill();
    let owner = json!({ "id": 1, "login": "octo", "type": "Organization" });
    site.answers("api.github.com/users/octo", &owner.to_string());
    let one = |name: &str, private: bool, fork: bool| json!({ "full_name": format!("octo/{name}"), "description": null, "default_branch": "main", "private": private, "fork": fork });
    let all = json!([
        one("garden", false, false),
        one("shed", true, false),
        one("pond", false, true)
    ]);
    let at = "api.github.com/orgs/octo/repos?per_page=100&page=1";
    site.answers(at, &all.to_string());
}

#[actix_web::test]
async fn an_organisation_shows_what_it_has_and_hands_over_the_chosen() {
    let tmp = tempfile::tempdir().unwrap();
    organisation(&Site::at(tmp.path()));
    let mut tour = Tour::at(tmp.path()).await;
    tour.eva("repoCreate", json!({ "input": { "name": "pond" } }))
        .await;
    let find = json!({ "input": { "address": "https://github.com/octo" } });
    let found = tour.eva("repoImportFind", find).await;
    assert_eq!(
        (&found["profile"], &found["site"]),
        (&json!(true), &json!("GitHub"))
    );
    let read = |key: &str| -> Vec<Value> {
        let all = found["repos"].as_array().unwrap().iter();
        all.map(|one| one[key].clone()).collect()
    };
    assert_eq!(read("name"), ["garden", "shed", "pond"]);
    assert_eq!(read("private"), [false, true, false]);
    assert_eq!(read("taken"), [false, false, true]);

    let many = json!({ "address": "https://github.com/octo", "names": ["garden", "shed", "pond"], "visibility": "public" });
    let started = tour.eva("repoImportMany", json!({ "input": many })).await;
    let repos = started["repos"].as_array().unwrap();
    let open_to: Vec<_> = repos.iter().map(|one| &one["visibility"]).collect();
    assert_eq!(open_to, ["public", "private"], "{started}");
    assert_eq!(started["left"][0]["name"], "pond");
    assert_eq!(ended(&mut tour).await["importing"], Value::Null);
}

#[actix_web::test]
async fn a_repository_is_no_profile() {
    let tmp = tempfile::tempdir().unwrap();
    organisation(&Site::at(tmp.path()));
    let mut tour = Tour::at(tmp.path()).await;
    let find = json!({ "input": { "address": "octo/garden" } });
    let found = tour.eva("repoImportFind", find).await;
    assert_eq!(found["profile"], false);
    assert_eq!(found["repos"][0]["name"], "garden");
}
