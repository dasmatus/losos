use super::*;
use serde_json::json;

#[test]
fn an_add_on_is_granted_where_it_was_installed() {
    let registry = json!({
        "slug": "ins-a", "display": "M".repeat(99), "owner": "someone",
        "transport": { "type": "stdio", "command": "socat", "args": [] },
    });
    let manifest = json!({
        "target": "assistant", "assistantSlug": "helper", "registry": registry,
    });
    let entry = StoreManifest(&manifest).entry().unwrap();
    assert_eq!((&**entry.owner(), entry.display().len()), ("everyone", 64));
    assert!(entry.grants("helper") && !entry.grants("other"));
    let manifest = json!({ "target": "box", "registry": registry });
    let entry = StoreManifest(&manifest).entry().unwrap();
    assert!(entry.grants("helper") && entry.grants("other"));
    assert_eq!(StoreManifest(&json!({})).entry(), None);
}
