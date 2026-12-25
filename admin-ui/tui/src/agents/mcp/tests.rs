use serde_json::{json, Value};

use super::BoxTool;

fn listing(name: &str, kind: &str, takes: &[&str], needs: &[&str]) -> Value {
    let properties: serde_json::Map<String, Value> = takes
        .iter()
        .map(|key| ((*key).to_string(), json!({})))
        .collect();
    json!({
        "name": name,
        "inputSchema": { "type": "object", "properties": properties, "required": needs },
        "_meta": { "losos/document": format!("{{ {name} }}"), "losos/kind": kind },
    })
}

fn tool(name: &str, kind: &str, takes: &[&str], needs: &[&str]) -> BoxTool {
    BoxTool::from_listing(&listing(name, kind, takes, needs)).unwrap()
}

#[test]
fn the_arguments_are_the_documents_variables() {
    let find = tool("cloud", "read", &["q", "path"], &["q"]);
    let asked = find.question(&json!({ "q": "tax & more" })).unwrap();
    assert_eq!(*asked.document(), "{ cloud }");
    assert_eq!(*asked.variables(), json!({ "q": "tax & more" }));
    assert_eq!(*asked.confirm(), None);
}

#[test]
fn a_stranger_or_a_missing_argument_never_reaches_the_box() {
    let find = tool("cloud", "read", &["q", "path"], &["q"]);
    for (bad, said) in [
        (json!({ "q": "a", "owner": "x" }), "takes no argument owner"),
        (json!({ "path": "/" }), "needs q"),
        (json!({ "q": null }), "needs q"),
        (json!(null), "needs q"),
        (json!(["q"]), "not an object"),
    ] {
        let why = find.question(&bad).unwrap_err();
        assert!(why.contains(said), "{why}");
    }
}

#[test]
fn a_destructive_call_carries_its_own_name_as_the_confirmation() {
    let stop = tool(
        "stop",
        "destructive",
        &["id", "confirm"],
        &["id", "confirm"],
    );
    let asked = stop
        .question(&json!({ "id": "a1", "confirm": "stop" }))
        .unwrap();
    assert_eq!(asked.confirm().as_deref(), Some("stop"));
    assert_eq!(*asked.variables(), json!({ "id": "a1" }), "not a variable");
    let unasked = stop.question(&json!({ "id": "a1" })).unwrap_err();
    assert!(unasked.contains("cannot be undone"), "{unasked}");
    let wrong = json!({ "id": "a1", "confirm": "yes" });
    assert!(stop.question(&wrong).is_err());
}

#[test]
fn the_agent_reads_the_listing_without_the_document() {
    let read = tool("whoami", "read", &[], &[]);
    assert_eq!(read.listing()["_meta"], json!({ "losos/kind": "read" }));
}

#[test]
fn a_listing_without_its_document_is_no_tool() {
    for bad in [
        json!({ "name": "x" }),
        json!({ "name": "x", "_meta": {} }),
        json!({ "name": "x", "_meta": { "losos/kind": "read" } }),
    ] {
        assert!(BoxTool::from_listing(&bad).is_none());
    }
}

#[test]
fn blank_optional_words_are_left_out_and_the_rest_are_trimmed() {
    let folder = tool("cloud_list_folder", "read", &["path"], &[]);
    let root = folder.question(&json!({ "path": "" })).unwrap();
    assert_eq!(*root.variables(), json!({}));

    let with = tool(
        "mail_with",
        "read",
        &["person", "address", "limit"],
        &["person"],
    );
    let asked = with
        .question(&json!({ "person": " eva ", "address": " \t", "limit": 5 }))
        .unwrap();
    assert_eq!(*asked.variables(), json!({ "person": "eva", "limit": 5 }));
    // The box itself says what is wrong with a blank one it needs.
    let nobody = with.question(&json!({ "person": " " })).unwrap();
    assert_eq!(*nobody.variables(), json!({ "person": "" }));
}

#[test]
fn what_a_person_wrote_is_sent_as_it_is() {
    let send = tool("send", "write", &["input", "text", "id"], &["input"]);
    let given = json!({ "input": { "body": " hi\n", "cc": "" }, "text": "  \n", "id": "a" });
    assert_eq!(*send.question(&given).unwrap().variables(), given);
    let blank = json!({ "input": " ", "text": "" });
    assert_eq!(*send.question(&blank).unwrap().variables(), blank);
}
