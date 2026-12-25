//! Calls of the tools the box lists, by way of the server.

use alloc::string::ToString;

use serde_json::{json, Value};

use super::fakes::{call, FakeBox};
use super::listed_tools::listing;

#[test]
fn a_listed_call_is_the_listings_own_document() {
    let lososd = FakeBox::answering(&[
        ("agentTools", json!({ "tools": [listing("destructive")] })),
        ("mutation { cloudFile }", json!({ "ok": true })),
    ]);
    let args = json!({ "id": "7", "confirm": "cloud_file" });
    let (text, failed) = call(&lososd, "cloud_file", &args);
    assert!(!failed);
    let digest = "sha256:4062edaf750fb8074e7e83e0c9028c94e32468a8b6f1614774328ef045150f93";
    // As text, so that the order of the keys counts.
    let wanted = json!({
        "answer": { "ok": true },
        "validation": {
            "tool": "cloud_file", "route": "cloudFile", "options": args, "status": "written",
            "code": 200, "digest": digest, "document": { "ok": true }, "matched": true,
        },
    });
    assert_eq!(text, wanted.to_string());
    assert_eq!(lososd.asked().borrow()[1].confirm(), Some("cloud_file"));
}

#[test]
fn a_refused_listed_call_keeps_the_boxs_words() {
    let lososd = FakeBox::answering(&[("agentTools", json!({ "tools": [listing("read")] }))]);
    let args = json!({ "id": "7" });
    let (text, failed) = call(&lososd, "cloud_file", &args);
    assert!(failed);
    let wanted = json!({
        "answer": { "error": "not yours" },
        "validation": {
            "tool": "cloud_file", "route": "cloudFile", "options": args, "status": "failed",
            "code": 403, "matched": false, "error": "not yours",
        },
    });
    assert_eq!(text, wanted.to_string());
}

#[test]
fn an_unknown_tool_is_an_error_the_model_reads() {
    let lososd = FakeBox::answering(&[("agentTools", json!({ "tools": [] }))]);
    let (why, failed) = call(&lososd, "not_a_tool", &json!({}));
    assert_eq!((why.as_str(), failed), ("no such tool: not_a_tool", true));
    // A box that refuses the list is quoted, not taken for one without tools.
    let (why, failed) = call(&FakeBox::default(), "not_a_tool", &json!({}));
    assert_eq!((why.as_str(), failed), ("not yours", true));
    for odd in [Value::Null, json!([]), json!(7)] {
        let lososd = FakeBox::answering(&[("agentTools", odd)]);
        let (why, _) = call(&lososd, "not_a_tool", &json!({}));
        assert_eq!(why, "the box listed no tools");
    }
}
