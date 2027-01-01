use super::*;
use alloc::boxed::Box;
use serde_json::json;

mod gate;
mod literals;
mod managed;
mod requires;

/// A small document in the shape `nix/options-doc.nix` produces.
fn sample() -> OptionsDoc {
    OptionsDoc::parse(include_str!("tests/sample.json")).unwrap()
}

#[test]
fn the_editor_kinds_round_trip_through_serde() {
    let doc = sample();
    assert_eq!(
        doc.find("hostName").unwrap().editor,
        Editor::Str {
            pattern: None,
            form: None
        }
    );
    assert_eq!(
        doc.find("storage.fillPercent").unwrap().editor,
        Editor::Int {
            min: Some(50),
            max: Some(100)
        }
    );
    assert_eq!(
        doc.find("tls.certFile").unwrap().editor,
        Editor::Nullable {
            inner: Box::new(Editor::Str {
                pattern: None,
                form: Some("path".into())
            })
        }
    );
    let back =
        serde_json::to_value(&doc.find("repos.site.defaultPrivate").unwrap().editor).unwrap();
    assert_eq!(
        back,
        json!({"kind":"enum","values":["last","private","public"]})
    );
}

#[test]
fn an_unknown_version_is_refused() {
    assert!(OptionsDoc::parse(r#"{"version": 2, "options": []}"#).is_err());
}

#[test]
fn join_adds_the_set_literal_and_lists_strays() {
    let doc = sample();
    let out = doc.join("{ ... }:\n{\n  losos.hostName = \"box2\";\n  losos.cfd.enable = true;\n  losos.keyring.enable = true;\n  losos.ghost = 1;\n}\n",
    );
    let opts = out["options"].as_array().unwrap();
    let by = |n: &str| opts.iter().find(|o| o["name"] == n).unwrap().clone();
    assert_eq!(by("hostName")["set"], "\"box2\"");
    assert_eq!(by("repos.enable")["set"], Value::Null);
    // The legacy spelling lands on the option it became, and a retired
    // one is no stray: lososd drops it on the next write.
    assert_eq!(by("edgeGateway.tunnel.enable")["set"], "true");
    assert_eq!(out["stray"], json!([{"key": "ghost", "value": "1"}]));
    assert_eq!(out["available"], true);
    let out = doc.join("{ ... }:\n{\n  losos.git.enable = false;\n}\n");
    let opts = out["options"].as_array().unwrap();
    let git = opts.iter().find(|o| o["name"] == "repos.enable").unwrap();
    assert_eq!(git["set"], "false", "the old switch is LosOS Repos's now");
    assert_eq!(out["stray"], json!([]));
}

#[test]
fn join_keeps_needs_and_leaves_it_off_the_rest() {
    let doc = sample();
    let out = doc.join("{ ... }:\n{\n}\n");
    let opts = out["options"].as_array().unwrap();
    let by = |n: &str| opts.iter().find(|o| o["name"] == n).unwrap().clone();
    assert_eq!(by("vms.host")["needs"], "sharingMyStorage");
    assert!(by("repos.enable").get("needs").is_none());
}
