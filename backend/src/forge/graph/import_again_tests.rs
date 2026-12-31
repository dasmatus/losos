//! Deleting an imported repository, then importing it again.

use super::import_site::Site;
use super::import_tests::ended;
use super::tour::Tour;
use serde_json::{json, Value};
use std::time::Duration;

/// The projects eva's pages list.
async fn projects(tour: &mut Tour) -> Vec<Value> {
    let home = tour.eva("trackerHome", json!({})).await;
    home["projects"].as_array().unwrap().clone()
}

#[actix_web::test]
async fn the_second_import_finds_nothing_of_the_first() {
    let tmp = tempfile::tempdir().unwrap();
    let site = Site::at(tmp.path());
    site.fill();
    let mut tour = Tour::at(tmp.path()).await;
    let garden = json!({ "owner": "eva", "repo": "garden" });
    let input = json!({ "input": { "address": "octo/garden" } });
    for _ in 0..2 {
        tour.eva("repoImport", input.clone()).await;
        let repo = ended(&mut tour).await;
        assert_eq!(repo["importing"], Value::Null);
        assert_eq!(projects(&mut tour).await.len(), 1);
        assert_eq!(tour.eva("repoDelete", garden.clone()).await, true);
        assert_eq!(projects(&mut tour).await.len(), 0);
    }
}

#[actix_web::test]
async fn an_import_stops_when_its_repository_is_deleted() {
    let tmp = tempfile::tempdir().unwrap();
    let site = Site::at(tmp.path());
    site.fill();
    site.hold();
    let mut tour = Tour::at(tmp.path()).await;
    let garden = json!({ "owner": "eva", "repo": "garden" });
    let input = json!({ "input": { "address": "octo/garden" } });
    tour.eva("repoImport", input).await;
    site.asked().await;
    assert_eq!(tour.eva("repoDelete", garden.clone()).await, true);
    let empty = json!({ "input": { "name": "garden" } });
    tour.eva("repoCreate", empty).await;
    site.go_on();
    actix_web::rt::time::sleep(Duration::from_secs(1)).await;
    let all = json!({ "owner": "eva", "repo": "garden", "state": "all" });
    let pulls = tour.eva("pulls", all).await;
    assert_eq!(pulls.as_array().unwrap().len(), 0, "{pulls}");
    let branches = tour.eva("branches", garden).await;
    assert_eq!(branches.as_array().unwrap().len(), 0, "{branches}");
}
