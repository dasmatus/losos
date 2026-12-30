//! What a Docker Hub search is worth.

use losos_store_core::ServiceQuery;

#[test]
fn a_search_is_worth_the_most_used_image_of_that_name() {
    let body = r#"{"count":5,"results":[
        {"repo_name":"linuxserver/syncthing","short_description":"Theirs","pull_count":950},
        {"repo_name":"bitnamicharts/syncthing","short_description":"A chart","pull_count":900},
        {"repo_name":"syncthing/relaysrv","short_description":"The relay","pull_count":800},
        {"repo_name":"someone/syncthing","short_description":"","pull_count":1},
        {"repo_name":"syncthing/syncthing","short_description":"File sync","pull_count":700},
        {"repo_name":"Bad Name/syncthing","pull_count":999}
    ]}"#;
    let item = ServiceQuery::Syncthing.best(body).unwrap();
    assert_eq!(*item.id(), "service:dockerhub:syncthing:syncthing");
    assert_eq!(*item.name(), "Syncthing");
    assert_eq!(*item.install_ref(), "syncthing/syncthing:latest");
    assert_eq!(item.category().as_deref(), Some("files"));
    assert_eq!(item.verified(), None);

    let official = r#"{"results":[{"repo_name":"postgres","is_official":true}]}"#;
    let item = ServiceQuery::Postgres.best(official).unwrap();
    assert_eq!(*item.publisher(), "Docker Official Images");
    assert_eq!(item.verified(), Some(true));
    assert_ne!(*item.summary(), "");
    assert!(ServiceQuery::Redis.best(official).is_none());
    assert!(ServiceQuery::Redis.best("no JSON").is_none());
}
