//! Sharing with people on other boxes, from one box with no other in reach.

use super::desk::Desk;
use serde_json::json;

#[actix_web::test]
async fn a_share_is_offered_changed_and_taken_back() {
    let desk = Desk::in_a_mesh();
    let file = desk.put("shared.md", "# Shared\n").await;
    let own = desk.ask("meshBox", json!({})).await;
    assert!(own.to_string().contains("here"), "{own}");
    let input = json!({ "fileId": file, "to": "jan@there", "perm": "read" });
    let made = desk.ask("shareCreate", json!({ "input": input })).await;
    let id = &made["id"];
    let sent = desk.ask("sharesSent", json!({ "fileId": file })).await;
    assert_eq!(sent.as_array().unwrap().len(), 1, "{sent}");
    let change = json!({ "id": id, "input": { "perm": "edit" } });
    assert_eq!(desk.ask("shareUpdate", change).await, true);
    assert_eq!(desk.ask("shareRemove", json!({ "id": id })).await, true);
    let document = desk.ask("document", json!({ "file": file })).await;
    assert!(document.to_string().contains("shared.md"), "{document}");
}

#[actix_web::test]
async fn a_share_nobody_made_is_not_there() {
    let desk = Desk::in_a_mesh();
    let received = desk.ask("sharesReceived", json!({})).await;
    assert_eq!(received, json!([]));
    for field in ["shareFolder", "shareAccept", "shareDecline"] {
        let refused = desk.refused(field, json!({ "id": "none" })).await;
        assert_eq!(refused.0, 404, "{field}: {refused:?}");
    }
}

#[actix_web::test]
async fn a_box_in_no_mesh_has_no_sharing() {
    let desk = Desk::new();
    assert_eq!(
        desk.refused("meshBox", json!({})).await,
        (404, "notFound".into())
    );
}
