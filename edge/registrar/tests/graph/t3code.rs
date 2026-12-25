//! T3 Code's state both ways, for a box that is listed and one that is not.

use losos_registrar::t3code::T3Opts;
use serde_json::{json, Value};

use crate::common::{Edge, TenantSpec, GOOD_TOKEN, OTHER_TOKEN};
use crate::twin::Twin;

#[tokio::test]
async fn t3_code_is_told_the_same_both_ways() {
    let boxes = [
        TenantSpec::new("den", "den.example.test", GOOD_TOKEN),
        TenantSpec::new("attic", "attic.example.test", OTHER_TOKEN),
    ];
    let edge = Edge::start_custom("graph-t3code", &boxes, |opts, dir| {
        let listed = vec!["den".to_string()];
        let status = Some(dir.join("status.json"));
        let t3code = T3Opts::new(dir.join("door.sock"), listed, (26980, 26989), status);
        opts.set_t3code(Some(t3code.expect("options")));
    })
    .await;
    let den = Twin::new(&edge, "den", GOOD_TOKEN);

    let (status, told) = den.same("/t3code", json!({})).await;
    assert_eq!((status, &told["state"]), (200, &json!("starting")));
    assert_eq!(told["code"], Value::Null);

    let waiting = r#"{"state":"waiting","code":"ABCD-1234"}"#;
    std::fs::write(edge.dir().join("status.json"), waiting).expect("write");
    let (_, told) = den.same("/t3code", json!({})).await;
    assert_eq!(told["code"], "ABCD-1234");

    let attic = Twin::new(&edge, "attic", OTHER_TOKEN);
    assert_eq!(attic.same("/t3code", json!({})).await.0, 404);
    edge.shutdown().await;
}
