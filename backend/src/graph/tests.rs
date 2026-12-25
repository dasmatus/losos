use std::collections::{BTreeMap, BTreeSet};
use std::io::ErrorKind;

use losos_graph::{Call, Carrier, Payload};
use serde::Deserialize;

use super::{Graph, Loopback};
use crate::patience::Patience;

#[derive(Deserialize)]
struct Sections {
    routes: BTreeMap<String, String>,
}

#[derive(Deserialize)]
struct Kept {
    kept: BTreeMap<String, String>,
}

#[test]
fn every_route_is_one_field_or_kept_with_a_reason() {
    let sections: Sections = serde_json::from_str(include_str!("../../sections.json")).unwrap();
    let kept: Kept = serde_json::from_str(include_str!("../../graphql/kept.json")).unwrap();
    let mut sorted = BTreeSet::new();
    let schema = Graph::schema();
    let fields = schema
        .routes()
        .iter()
        .map(|(_, route)| format!("{} {}", route.method(), route.pattern()));
    for route in fields {
        assert!(sorted.insert(route.clone()), "{route} has two fields");
    }
    // One kept for a page's frame or download may have a field beside it.
    sorted.extend(kept.kept.into_keys());
    let listed: BTreeSet<String> = sections.routes.into_keys().collect();
    let missing: Vec<_> = listed.difference(&sorted).collect();
    assert!(
        missing.is_empty(),
        "give these routes a field in backend/graphql/, or a reason in kept.json: {missing:?}"
    );
    let unknown: Vec<_> = sorted.difference(&listed).collect();
    assert!(
        unknown.is_empty(),
        "the schema names routes sections.json does not: {unknown:?}"
    );
}

#[test]
fn a_field_is_named_like_the_tool_for_its_route() {
    let catalogue = crate::agents::Catalogue::bare();
    for (field, route) in Graph::schema().routes() {
        let Some(tool) = catalogue.for_route(route.method(), route.pattern()) else {
            continue;
        };
        let snake = field.chars().fold(String::new(), |mut snake, letter| {
            if letter.is_ascii_uppercase() {
                snake.push('_');
            }
            snake.push(letter.to_ascii_lowercase());
            snake
        });
        assert_eq!(snake, *tool.name());
    }
}

/// A caller's way in to a port where nothing listens.
fn loopback(terminal: bool, reads: bool) -> Loopback {
    Loopback {
        port: 1,
        remote: "127.0.0.1".to_string(),
        passed: Vec::new(),
        terminal,
        reads,
    }
}

fn call(method: &str, pattern: &str) -> Call {
    Call::build()
        .method(method.to_string())
        .pattern(pattern.to_string())
        .target(pattern.to_string())
        .payload(Payload::None)
        .done()
}

#[tokio::test]
async fn a_terminal_token_reaches_no_access_field() {
    let loopback = loopback(true, false);
    let tokens = call("POST", "/api/access/tokens");
    assert_eq!(loopback.carry(tokens).await.status(), 403);
    // An argument the terminal's own call would be refused for.
    let mut pages = call("GET", "/api/pages/{page}");
    pages.set_target("/api/pages/a%2E%2Eb".to_string());
    assert_eq!(loopback.carry(pages).await.status(), 403);
    // Past that check: nothing listens on the port.
    assert_eq!(
        loopback.carry(call("POST", "/api/grow")).await.status(),
        502
    );
}

#[tokio::test]
async fn a_get_reaches_only_get_routes() {
    let loopback = loopback(false, true);
    let find = call("POST", "/api/find");
    assert_eq!(loopback.carry(find).await.status(), 405);
    assert_eq!(loopback.carry(call("GET", "/api/me")).await.status(), 502);
}

#[test]
fn only_a_model_gets_longer_than_ten_minutes() {
    let schema = Graph::schema();
    let longer: Vec<_> = schema
        .routes()
        .iter()
        .filter(|(_, route)| Patience::of(route.pattern()).limit().as_secs() != 600)
        .map(|(field, _)| field.as_str())
        .collect();
    assert_eq!(longer, ["marketLlmChat"]);
    let chat = Patience::of("/api/market/llm/chat");
    assert_eq!(chat.limit().as_secs(), 1200);
}

#[test]
fn a_write_that_ran_out_of_time_has_an_unknown_outcome() {
    let said = |method: &str, kind| Loopback::failed(method, kind).body()["error"].to_string();
    assert!(said("POST", ErrorKind::TimedOut).contains("outcome is unknown"));
    assert!(!said("GET", ErrorKind::TimedOut).contains("unknown"));
    assert!(!said("POST", ErrorKind::ConnectionRefused).contains("unknown"));
}

#[test]
fn a_document_stays_text_and_a_refusal_of_one_stays_json() {
    let raw = |status, body: &str| {
        crate::access::RawAnswer::build()
            .status(status)
            .content_type(Some("text/html; charset=utf-8".to_string()))
            .body(body.as_bytes().to_vec())
            .done()
    };
    assert_eq!(*Loopback::read(&raw(200, "7")).body(), "7");
    assert_eq!(
        Loopback::read(&raw(404, "{\"error\":\"x\"}")).body()["error"],
        "x"
    );
}
