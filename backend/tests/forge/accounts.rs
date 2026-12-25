//! The people of the box, with their tokens, made the way lososd makes them.

use serde_json::json;

use super::{ask, Server};

/// The owner's account and a token, made the way lososd makes them.
pub(crate) fn owner_token(s: &Server, scopes: &[&str], name: &str) -> String {
    let admin = format!("token {}", s.admin);
    let (status, _) = ask(
        s.port,
        "adminAccountEnsure",
        Some(&admin),
        json!({
            "login": "notshared",
            "input": { "full_name": "Owner", "email": "owner@example.org", "admin": true },
        }),
    );
    assert_eq!(status, 200);
    let (status, body) = ask(
        s.port,
        "adminTokenCreate",
        Some(&admin),
        json!({
            "login": "notshared",
            "input": { "name": name, "scopes": scopes, "replace": true },
        }),
    );
    assert_eq!(status, 200, "{body}");
    body["token"].as_str().unwrap().to_string()
}

/// A second person on the box, with a token, made the way lososd does.
pub(crate) fn person_token(s: &Server, login: &str) -> String {
    let admin = format!("token {}", s.admin);
    let (status, body) = ask(
        s.port,
        "adminAccountEnsure",
        Some(&admin),
        json!({
            "login": login,
            "input": { "full_name": login, "email": format!("{login}@example.org") },
        }),
    );
    assert_eq!(status, 200, "{body}");
    let (status, body) = ask(
        s.port,
        "adminTokenCreate",
        Some(&admin),
        json!({
            "login": login,
            "input": { "name": "laptop", "scopes": ["all"], "replace": true },
        }),
    );
    assert_eq!(status, 200, "{body}");
    body["token"].as_str().unwrap().to_string()
}
