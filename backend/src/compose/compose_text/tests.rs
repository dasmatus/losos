//! Reading a Compose file's text.

use super::ComposeText;
use serde_json::json;

fn said(text: &str) -> String {
    let refused = ComposeText::new(text).read().unwrap_err();
    refused.value().clone()
}

#[test]
fn yaml_with_anchors_and_json_read_the_same() {
    let yaml = "x-all: &all\n  restart: always\nservices:\n  web:\n    <<: *all\n    \
                environment: { 8080: on, MODE: 0755 }\n    ports: [\"22:22\", 80]\n";
    let doc = ComposeText::new(yaml).read().unwrap();
    let web = &doc["services"]["web"];
    assert_eq!(web["restart"], "always");
    assert_eq!(web["ports"], json!(["22:22", 80]));
    assert_eq!(web["environment"]["8080"], "on");
    assert_eq!(ComposeText::new(&doc.to_string()).read().unwrap(), doc);
}

#[test]
fn what_cannot_be_read_says_where() {
    assert!(said("services:\n  web: [\n").contains("line"));
    assert!(said("services: {}\nservices: {}\n").contains("duplicate"));
    assert!(said("# nothing\n").contains("empty"));
    assert!(said("services: !odd {}\n").contains("!odd"));
}
