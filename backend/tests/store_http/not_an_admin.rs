//! A person who is not an administrator may not change the store.

use super::*;

#[test]
fn a_person_who_is_not_an_administrator_is_forbidden_from_store_mutations() {
    let d = Daemon::start();

    let (status, body) = d.as_person(
        "eva",
        "DELETE",
        &format!("/api/store/installed/{SERVICE_ID}"),
        "",
    );
    assert_eq!(status, 403, "remove a service: {body}");

    let (status, body) = d.as_person(
        "eva",
        "POST",
        "/api/store/share",
        &json!({ "itemId": "tag-assistant:loso", "mode": "link" }).to_string(),
    );
    assert_eq!(status, 403, "create a share: {body}");

    let (status, body) = d.as_person(
        "eva",
        "DELETE",
        &format!("/api/store/share/{SHARE_TOKEN}"),
        "",
    );
    assert_eq!(status, 403, "revoke a share: {body}");

    let (status, body) = d.as_person(
        "eva",
        "DELETE",
        &format!("/api/store/installed/{MCP_ID}"),
        "",
    );
    assert_eq!(status, 200, "remove an MCP still matches install: {body}");
    assert_eq!(body["deleted"], true);

    let (status, body) = d.as_person(
        "ada",
        "DELETE",
        &format!("/api/store/installed/{SERVICE_ID}"),
        "",
    );
    assert_eq!(status, 200, "an administrator may remove a service: {body}");
    assert_eq!(body["deleted"], true);
}
