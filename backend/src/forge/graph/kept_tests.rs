//! Which addresses a listener answers: each route behind the API is one
//! field of the schema and has no address, and each that keeps one has its
//! reason in `kept.json`.

use std::collections::BTreeSet;

use actix_web::http::{Method, StatusCode};
use actix_web::test::TestRequest;
use serde_json::Value;

use super::test_app::TestBox;
use super::Graph;

/// Route tables, read from their source.
struct Table;

impl Table {
    /// `GET /api/v1/user` for every `.route("/user", web::get()…)`.
    fn read(source: &str) -> Vec<String> {
        source
            .split(".route(")
            .skip(1)
            .map(|rest| {
                let path = rest.split('"').nth(1).unwrap();
                let method = rest.split("web::").nth(1).unwrap();
                let method = method.split('(').next().unwrap().to_uppercase();
                format!("{method} /api/v1{path}")
            })
            .collect()
    }

    fn behind() -> Vec<String> {
        [
            include_str!("../api.rs"),
            include_str!("../api/tokens.rs"),
            include_str!("../code.rs"),
            include_str!("../commits.rs"),
            include_str!("../pulls.rs"),
            include_str!("../pulls/listing.rs"),
            include_str!("../reviewer/api.rs"),
            include_str!("../tracker/api.rs"),
            include_str!("../tracker/api/inbox.rs"),
            include_str!("../importing.rs"),
            include_str!("../wiki.rs"),
            include_str!("../worktrees.rs"),
        ]
        .into_iter()
        .flat_map(Self::read)
        .collect()
    }

    fn kept() -> Vec<String> {
        [
            include_str!("kept.rs"),
            include_str!("../matrix.rs"),
            include_str!("../tracker/api/files.rs"),
        ]
        .into_iter()
        .flat_map(Self::read)
        .collect()
    }

    /// A request for the route, with something for each parameter.
    fn request(route: &str) -> TestRequest {
        let (method, pattern) = route.split_once(' ').unwrap();
        let path: Vec<_> = pattern
            .split('/')
            .map(|part| match part {
                "{number}" => "1",
                part if part.starts_with('{') => "1.png",
                part => part,
            })
            .collect();
        TestRequest::default()
            .method(Method::from_bytes(method.as_bytes()).unwrap())
            .uri(&path.join("/"))
            .insert_header(("host", "box.local"))
    }
}

#[test]
fn every_route_behind_the_api_is_one_field() {
    let schema = Graph::schema().unwrap();
    let mut fields: Vec<_> = schema
        .routes()
        .iter()
        .map(|(_, route)| format!("{} {}", route.method(), route.pattern()))
        .collect();
    let mut routes = Table::behind();
    assert!(routes.len() > 80, "the tables were not read: {routes:?}");
    fields.sort();
    routes.sort();
    assert_eq!(fields, routes);
}

#[test]
fn every_kept_address_has_its_reason() {
    let kept: Value = serde_json::from_str(include_str!("kept.json")).unwrap();
    let reasons = kept["kept"].as_object().unwrap();
    assert!(reasons.values().all(|why| why.as_str() != Some("")));
    let named: BTreeSet<_> = reasons.keys().cloned().collect();
    assert_eq!(named, Table::kept().into_iter().collect());
}

#[actix_web::test]
async fn a_listener_answers_the_kept_addresses_and_no_other() {
    let tmp = tempfile::tempdir().unwrap();
    let on = TestBox::at(tmp.path(), true);
    for route in Table::behind() {
        let reply = on.send(Table::request(&route)).await;
        assert_eq!(reply.status(), StatusCode::NOT_FOUND, "{route}");
        assert_eq!(*reply.body(), Value::Null, "{route} was reached");
    }
    for route in Table::kept() {
        let reply = on.send(Table::request(&route)).await;
        let reached = reply.status() != StatusCode::NOT_FOUND || !reply.body().is_null();
        assert!(reached, "{route} is not served");
    }
}
