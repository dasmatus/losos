//! What an install and a share may ask for.

use losos_store_core::{InstallRequest, ShareRequest};
use serde_json::json;

#[test]
fn requests_validate_their_shapes_before_anything_is_written() {
    let good = json!({
        "itemId": "mcp:curated:filesystem", "target": "assistant",
        "assistantSlug": "main-bot", "values": {"path": "/srv"}
    });
    assert!(InstallRequest::parse(&good).is_ok());
    for bad in [
        json!({"itemId":"x","target":"assistant"}),
        json!({"itemId":"../x","target":"box"}),
        json!({"itemId":"x","target":"cloud"}),
    ] {
        assert!(InstallRequest::parse(&bad).is_err(), "{bad}");
    }
    assert!(InstallRequest::parse(&json!({
        "itemId": "x", "target": "box", "values": {}
    }))
    .is_ok());
    let link = json!({"itemId":"tag-skill:find","mode":"link","values":{"secret":"x"}});
    assert!(ShareRequest::parse(&link, |raw| Some(raw.into())).is_err());
    let git =
        json!({"itemId":"tag-skill:find","mode":"git","repoUrl":"git@github.com:me/private.git"});
    assert!(ShareRequest::parse(&git, |raw| Some(raw.into())).is_ok());
}

#[test]
fn a_share_keeps_the_time_the_clock_side_reads() {
    let doc = |when: serde_json::Value| json!({"itemId": "tag-skill:find", "mode": "link", "expiresAt": when});
    let read =
        |when| ShareRequest::parse(&doc(when), |raw| (raw == "soon").then(|| "later".into()));
    let share = read(json!(" soon ")).unwrap();
    assert_eq!(share.expires_at().as_deref(), Some("later"));
    assert_eq!(*read(json!(null)).unwrap().expires_at(), None);
    let refused = |when| read(when).unwrap_err().to_string();
    assert_eq!(
        refused(json!("never")),
        "expiresAt must be an ISO-8601 time"
    );
    assert_eq!(
        refused(json!(5)),
        "expiresAt must be an ISO-8601 time or null"
    );
}
