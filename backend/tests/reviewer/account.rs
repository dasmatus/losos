//! A person of the box, with a token.

use serde_json::json;

use super::{ask, Server};

/// An account and a token, made the way lososd makes them.
pub(crate) fn account(s: &Server, login: &str, admin: bool) -> String {
    let a = format!("token {}", s.admin());
    let (status, body) = ask(
        s.port(),
        "adminAccountEnsure",
        Some(&a),
        json!({
            "login": login,
            "input": { "full_name": login, "email": format!("{login}@example.org"), "admin": admin },
        }),
    );
    assert_eq!(status, 200, "{body}");
    let (status, body) = ask(
        s.port(),
        "adminTokenCreate",
        Some(&a),
        json!({
            "login": login,
            "input": { "name": "laptop", "scopes": ["all"], "replace": true },
        }),
    );
    assert_eq!(status, 200, "{body}");
    body["token"].as_str().unwrap().to_string()
}
