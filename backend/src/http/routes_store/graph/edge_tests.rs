//! The edge that manages this box asks through GraphQL what its own routes
//! let it: the apps, and what anyone signed in may read.

use serde_json::{json, Value};

use super::test_box::TestBox;
use crate::edge::EdgeStatus;

/// What nginx's `losos-manage` server sends, with the edge's `token`.
fn edge(token: &str) -> [(String, String); 3] {
    let by = ("X-Losos-Edge-By", "eva");
    [("X-Losos-Via-Edge", "1"), ("X-Losos-Edge", token), by]
        .map(|(name, value)| (name.to_string(), value.to_string()))
}

/// The status behind each refused field, by its name.
fn refused(answer: &Value) -> Value {
    let errors = answer["errors"].as_array().into_iter().flatten();
    errors
        .map(|error| {
            let field = error["path"][0].as_str().unwrap().to_string();
            (field, error["extensions"]["status"].clone())
        })
        .collect()
}

#[actix_web::test]
async fn a_managing_edge_reaches_its_sections_by_field_and_no_others() {
    let url = "http://office.local:8443";
    let link = json!({
        "name": "office", "url": url, "source": "lan", "onNetwork": true,
        "tunnel": "192.168.1.2:2333", "tier": "secondary",
    });
    let status: EdgeStatus = serde_json::from_value(json!({
        "reachable": true, "lan_searched": true, "edges": [link], "path": link,
    }))
    .unwrap();
    let state = json!({ "mode": "local", "sharing": false, "managed_by": url });
    let here = TestBox::start("edge", &state, |backend| backend.seen_edges(status));
    let file = here.dir().join("proxy-token");
    std::fs::write(&file, "the-boxs-own-token\n").unwrap();
    std::env::set_var("LOSOS_PROXY_TOKEN_FILE", &file);

    let read = "{ whoami { admin spareKey sections } boxState { mode } appsList { available } \
                storage { totalBytes } recoveryCode { code } peopleList { standalone } }";
    let (status, answer) = here.ask(&edge("the-boxs-own-token"), read).await;
    assert_eq!(status, 200, "{answer}");
    let me = json!({ "admin": false, "spareKey": false, "sections": ["apps"] });
    assert_eq!(answer["data"]["whoami"], me, "{answer}");
    assert_eq!(answer["data"]["boxState"]["mode"], "local");
    let closed = json!({ "storage": 403, "recoveryCode": 403, "peopleList": 403 });
    assert_eq!(refused(&answer), closed, "{answer}");

    // Its POST gets in, and each write is still its route's to refuse.
    let write = r#"mutation { appRemove(input: { release: "../x" }) { release }
        picturesSettingsSet(input: { blur: "never" }) { blur }
        edgePath(input: { url: null }) { __typename } }"#;
    let (status, answer) = here.ask(&edge("the-boxs-own-token"), write).await;
    assert_eq!(status, 200, "{answer}");
    let found = refused(&answer);
    assert_ne!(found["appRemove"], 403, "{answer}");
    assert_eq!(found["picturesSettingsSet"], 403, "{answer}");
    assert_eq!(found["edgePath"], 403, "{answer}");

    // The box wrote down who asked for the one it let in.
    let log = std::fs::read(here.dir().join("gateway-log.json")).unwrap();
    let log: Value = serde_json::from_slice(&log).unwrap();
    let entry = &log["changes"][0];
    let made = json!([entry["gateway"], entry["by"], entry["outcome"]]);
    assert_eq!(made, json!([url, "eva", "rejected"]), "{log}");

    let (status, _) = here.ask(&edge("another-token"), read).await;
    assert_eq!(status, 401);
}
