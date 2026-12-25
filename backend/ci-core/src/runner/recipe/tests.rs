use super::*;
use serde_json::json;

fn request(with: &Value) -> Request {
    Request::of(with.as_object().unwrap())
}

#[test]
fn recipes_stay_in_the_workspace_and_keys_are_hex() {
    for bad in ["", "../etc/x.rhai", "/etc/x.rhai", "./x.rhai", "a/../../x"] {
        assert_eq!(
            request(&json!({ "recipe": bad })).check().unwrap_err(),
            "recipe is a path inside the workspace",
            "{bad}"
        );
    }
    assert!(request(&json!({ "recipe": "pkg/build.rhai" }))
        .check()
        .is_ok());
    assert!(
        request(&json!({ "recipe": "x.rhai", "command": "install" }))
            .check()
            .is_err()
    );
    assert!(Request::public_key("zz").is_err());
    let key = "AB".repeat(32);
    assert_eq!(Request::public_key(&key).unwrap(), "ab".repeat(32));
}

#[test]
fn keys_come_one_a_line_or_with_commas() {
    let asked = request(&json!({ "trust": "aa, bb\ncc", "permissive": true }));
    assert_eq!(asked.trust, ["aa", "bb", "cc"]);
    assert!(asked.permissive);
    assert_eq!(asked.command, "build");
    assert_eq!(
        asked.arguments(),
        ["--no-plugins", "build", "", "--permissive"]
    );
    let explain = request(&json!({ "command": "explain", "recipe": "x.rhai" }));
    assert_eq!(explain.arguments(), ["--no-plugins", "explain", "x.rhai"]);
}
