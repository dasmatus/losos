//! The body of an install, and what of it is refused.

use super::ComposeRequest;
use serde_json::{json, Value};

fn compose_body() -> Value {
    json!({
        "release": "board",
        "title": "Board",
        "compose": "services:\n  web:\n    image: board:1\n",
        "files": { "site/index.html": "<h1>hi</h1>", "app.env": "A=1" },
    })
}

#[test]
fn a_compose_request_refuses_what_it_cannot_write() {
    for (patch, why) in [
        (json!({ "compose": "" }), "empty"),
        (json!({ "compose": 3 }), "as text"),
        (
            json!({ "files": { "../x": "a" } }),
            "not one the box accepts",
        ),
        (
            json!({ "files": { "/etc/x": "a" } }),
            "not one the box accepts",
        ),
        (
            json!({ "files": { "a": "x", "a/b": "y" } }),
            "both a file and a folder",
        ),
        (json!({ "files": { "a": 1 } }), "must be text"),
        (json!({ "title": "a\nb" }), "one line"),
        (json!({ "release": "Board" }), ""),
    ] {
        let mut body = compose_body();
        for (key, value) in patch.as_object().unwrap() {
            body[key] = value.clone();
        }
        let refused = ComposeRequest::parse(&body).unwrap_err();
        assert!(refused.reason().contains(why), "{why}: {refused}");
    }
    let mut body = compose_body();
    body["compose"] = json!({ "services": { "web": { "image": "x" } } });
    assert!(ComposeRequest::parse(&body)
        .unwrap()
        .source
        .compose()
        .contains("\"image\":\"x\""));
}
