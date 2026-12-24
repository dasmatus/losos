use alloc::collections::BTreeSet;
use alloc::string::{String, ToString as _};
use alloc::vec::Vec;

use serde_json::Value;

use super::{Catalogue, Kind};

/// Every route `sections.json` lets a caller reach, as `METHOD /path`.
fn reachable() -> BTreeSet<String> {
    let table: Value = serde_json::from_str(include_str!("../../sections.json")).unwrap();
    table["routes"]
        .as_object()
        .unwrap()
        .iter()
        .filter(|(_, section)| !matches!(section.as_str(), Some("public" | "internal")))
        .map(|(route, _)| route.clone())
        .collect()
}

#[test]
fn every_route_is_a_tool_or_never_and_only_once() {
    let catalogue = Catalogue::load();
    let mut sorted = BTreeSet::new();
    for route in catalogue
        .tools
        .iter()
        .map(|tool| tool.route().to_string())
        .chain(catalogue.never.keys().cloned())
    {
        assert!(
            sorted.insert(route.clone()),
            "{route} is sorted twice in agents.json"
        );
    }
    let reachable = reachable();
    let unsorted: Vec<_> = reachable.difference(&sorted).collect();
    assert!(
        unsorted.is_empty(),
        "sort these routes in backend/agents.json, as a tool or under never: {unsorted:?}"
    );
    let unknown: Vec<_> = sorted.difference(&reachable).collect();
    assert!(
        unknown.is_empty(),
        "agents.json names routes sections.json does not: {unknown:?}"
    );
}

#[test]
fn no_tool_name_is_written_twice() {
    // serde keeps the last of two equal keys without a word.
    let text = include_str!("../../agents.json");
    let written = text.matches("\"route\":").count();
    assert_eq!(written, Catalogue::load().tools.len());
}

#[test]
fn names_are_ones_every_mcp_client_takes() {
    for tool in Catalogue::load().tools {
        let name = &tool.name;
        assert!(
            (2..=64).contains(&name.len()),
            "{name} is too long or short"
        );
        assert!(name.starts_with(|c: char| c.is_ascii_lowercase()), "{name}");
        assert!(
            name.chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'),
            "{name} has a character other than a-z, 0-9 and _"
        );
    }
}

#[test]
fn the_kind_fits_the_method() {
    for tool in Catalogue::load().tools {
        match tool.method.as_str() {
            "GET" => assert_eq!(tool.kind(), Kind::Read, "{} only looks", tool.name),
            "DELETE" => assert_eq!(tool.kind(), Kind::Destructive, "{} deletes", tool.name),
            "POST" | "PUT" => {}
            other => panic!("{} has the method {other}", tool.name),
        }
    }
}

#[test]
fn secure_is_exactly_super_duper_secure_messaging() {
    for tool in Catalogue::load().tools {
        let sdsmm = tool.path.starts_with("/api/chat/super-duper-secure");
        assert_eq!(tool.secure(), sdsmm, "{}", tool.name);
    }
}

#[test]
fn a_destructive_tool_wants_its_own_name_to_confirm() {
    for tool in Catalogue::load().tools {
        let listing = tool.listing();
        let schema = &listing["inputSchema"];
        let required = schema["required"].as_array().unwrap();
        let wants = required.iter().any(|r| r == "confirm");
        assert_eq!(wants, tool.kind() == Kind::Destructive, "{}", tool.name);
        if wants {
            assert_eq!(schema["properties"]["confirm"]["const"], tool.name.as_str());
            assert_eq!(listing["annotations"]["destructiveHint"], true);
        }
    }
}

#[test]
fn every_path_id_is_a_required_argument() {
    for tool in Catalogue::load().tools {
        let listing = tool.listing();
        let required = listing["inputSchema"]["required"]
            .as_array()
            .unwrap()
            .clone();
        for param in tool.path_params() {
            assert!(
                required.iter().any(|r| r == param),
                "{} needs {param}",
                tool.name
            );
        }
    }
}

#[test]
fn documented_bodies_come_from_schema_json_not_twice() {
    let catalogue = Catalogue::load();
    let store = catalogue.named("store_install").unwrap();
    let body = &store.listing()["inputSchema"]["properties"]["body"];
    assert_eq!(body["properties"]["target"]["enum"][0], "assistant");
    for tool in &catalogue.tools {
        assert!(
            !(tool.documented.is_some() && tool.entry.body.is_some()),
            "{}: schema.json documents this body; drop it from agents.json",
            tool.name
        );
    }
}

#[test]
fn every_description_is_a_sentence() {
    for tool in Catalogue::load().tools {
        let does = &tool.entry.does;
        assert!(does.ends_with('.'), "{}: {does}", tool.name);
        assert!(
            !does.contains('\u{2014}'),
            "{}: no dashes in public text",
            tool.name
        );
    }
}

#[test]
fn a_route_finds_its_tool() {
    let catalogue = Catalogue::load();
    let tool = catalogue
        .for_route("delete", "/api/mail/messages/{id}")
        .unwrap();
    assert_eq!(tool.name, "mail_message_remove");
    assert!(catalogue.for_route("GET", "/api/recovery").is_none());
    assert!(catalogue.never.contains_key("GET /api/recovery"));
}
