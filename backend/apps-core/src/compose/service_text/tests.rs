//! The service-text checks, case by case.

use super::super::ServiceText;
use alloc::string::String;
use serde_json::{json, Value};

fn check(services: &Value) -> Result<(), String> {
    let Value::Object(m) = services else {
        panic!("services is a map")
    };
    ServiceText::new(m).check().map_err(|r| r.value().clone())
}

#[test]
fn a_plain_service_passes() {
    let ok = json!({
        "web": { "image": "docker.io/library/nginx:1.27-alpine@sha256:ab12", "platform": "linux/arm64/v8",
                 "environment": { "Q": "a \"quoted\" \\ value" }, "depends_on": ["db"] },
        "db": { "image": "postgres:17", "command": ["postgres", "-c", "fsync=off"] },
    });
    assert_eq!(check(&ok), Ok(()));
}

#[test]
fn a_script_or_a_value_may_span_lines() {
    let ok = json!({ "web": {
        "image": "a",
        "entrypoint": ["sh", "-c"],
        "command": ["set -e\n\techo one\necho two"],
        "environment": { "PEM": "-----BEGIN-----\nAAAA\n-----END-----\n" },
    } });
    assert_eq!(check(&ok), Ok(()));
}

#[test]
fn a_line_break_outside_a_quoted_word_is_refused() {
    for svc in [
        json!({ "image": "alpine\n[Service]\nExecStartPre=+/bin/sh -c id" }),
        json!({ "image": "a", "command": ["sh", "-c", "x\r\n[Service]"] }),
        json!({ "image": "a", "command": "sh -c x\n[Service]" }),
        json!({ "image": "a", "entrypoint": ["sh\n[Service]", "-c"] }),
        json!({ "image": "a", "environment": { "K\n[Service]": "v" } }),
        json!({ "image": "a", "labels": { "k\nExecStart=/x": "v" } }),
        json!({ "image": "a", "working_dir": "/x\u{0}y" }),
        json!({ "image": "a", "healthcheck": { "test": ["CMD", "x\u{85}y"] } }),
    ] {
        let e = check(&json!({ "web": svc })).unwrap_err();
        assert!(e.contains("control character"), "{e}");
    }
}

#[test]
fn an_image_or_platform_that_is_not_one_is_refused() {
    for image in ["alpine --privileged", "a\"b", "%h/x", "$X", "-flag", ""] {
        let e = check(&json!({ "web": { "image": image } })).unwrap_err();
        assert!(e.contains("image"), "{image}: {e}");
    }
    for platform in [
        "linux/amd64 --privileged",
        "linux",
        "linux//x",
        "Linux/AMD64",
        "a/b/c/d",
    ] {
        let e = check(&json!({ "web": { "image": "a", "platform": platform } })).unwrap_err();
        assert!(e.contains("platform"), "{platform}: {e}");
    }
    let e = check(&json!({ "web": { "image": "a", "platform": 3 } })).unwrap_err();
    assert!(e.contains("platform"), "{e}");
}

#[test]
fn names_and_orderings_stay_inside_the_app() {
    for name in ["../x", "a.b", "web-", "_web"] {
        let e = check(&json!({ name: { "image": "a" } })).unwrap_err();
        assert!(e.contains("cannot name a service here"), "{name}: {e}");
    }
    let e = check(&json!({ "web": { "image": "a", "depends_on": { "sshd": {} } } })).unwrap_err();
    assert!(e.contains("sshd"), "{e}");
}
