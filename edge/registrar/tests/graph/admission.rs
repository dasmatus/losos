//! Who is let in: the boxes the routes know, before their query is read.

use losos_edge_graph::EdgeGraph;
use serde_json::{json, Value};

use crate::common::{Edge, TenantSpec, GOOD_TOKEN, OTHER_TOKEN};
use crate::twin::{send, Twin};

fn boxes() -> Vec<TenantSpec> {
    vec![TenantSpec::new("mattbox", "mattbox.losos.cfd", GOOD_TOKEN)]
}

/// A request signed by `who` that does not parse as GraphQL.
fn broken(who: &Value) -> String {
    json!({ "query": "}{ not GraphQL", "extensions": who }).to_string()
}

fn who(id: &str, token: &str) -> Value {
    json!({ "appliance_id": id, "token": token })
}

#[tokio::test]
async fn a_stranger_is_refused_before_the_query_is_read() {
    let edge = Edge::start("graph-strangers", &boxes()).await;
    for stranger in [
        who("nobody", GOOD_TOKEN),
        who("mattbox", OTHER_TOKEN),
        who("mattbox", ""),
        json!({}),
        json!({ "appliance_id": "mattbox" }),
        Value::Null,
    ] {
        let (status, body) = send(&edge, &broken(&stranger)).await;
        assert_eq!((status, &*body), (401, "unauthorized"), "{stranger}");
    }
    // Neither the credentials' place nor a second copy of them lets one in.
    let beside = json!({
        "query": "mutation { deregister }", "appliance_id": "mattbox", "token": GOOD_TOKEN,
    });
    assert_eq!(send(&edge, &beside.to_string()).await.0, 401);
    // The box itself hears that its query does not parse, and nothing ran.
    let (status, body) = send(&edge, &broken(&who("mattbox", GOOD_TOKEN))).await;
    assert_eq!(status, 400, "{body}");
    assert!(body.contains("errors"), "{body}");
    edge.shutdown().await;
}

#[tokio::test]
async fn the_routes_and_graphql_refuse_in_the_same_words() {
    let edge = Edge::start("graph-same-refusal", &boxes()).await;
    let stranger = Twin::new(&edge, "nobody", GOOD_TOKEN);
    let named = json!({ "hostname": "nobody.losos.cfd" });
    let refused = stranger.same("/register", named).await;
    assert_eq!(refused, (401, json!("unauthorized")));

    let mattbox = Twin::new(&edge, "mattbox", GOOD_TOKEN);
    let elsewhere = json!({ "hostname": "evil.example" });
    assert_eq!(mattbox.same("/register", elsewhere).await.0, 403);
    // Not registered yet: the box is told to register again.
    let unknown = mattbox.same("/heartbeat", json!({})).await;
    assert_eq!(unknown, (404, json!("unknown appliance; re-register")));
    edge.shutdown().await;
}

#[tokio::test]
async fn open_enrolment_takes_a_new_box_and_no_second_one_of_its_name() {
    let edge = Edge::start_custom("graph-enrol", &boxes(), |opts, dir| {
        opts.set_enrol_dir(Some(dir.path_str("enrolled")));
    })
    .await;
    let named = json!({ "hostname": "newbox.local" });
    let newbox = Twin::new(&edge, "newbox", GOOD_TOKEN);
    // Before it registers, every other field knows it as little as the routes.
    let early = newbox.graph("/deregister", &json!({})).await;
    assert_eq!(early, (401, json!("unauthorized")));
    let (status, port) = newbox.graph("/register", &named).await;
    assert_eq!(status, 200, "{port}");
    assert_eq!(newbox.same("/register", named.clone()).await.1, port);
    assert_eq!(newbox.same("/heartbeat", json!({})).await.0, 204);

    // A known name with another token, enrolled or on the whitelist.
    for id in ["newbox", "mattbox"] {
        let (status, _) = send(&edge, &broken(&who(id, OTHER_TOKEN))).await;
        assert_eq!(status, 401, "{id}");
    }
    // A name and a token no enrolment takes.
    for bad in [who("Not A Label", GOOD_TOKEN), who("shorty", "short")] {
        assert_eq!(send(&edge, &broken(&bad)).await.0, 401, "{bad}");
    }
    edge.shutdown().await;
}

#[tokio::test]
async fn a_field_cannot_name_another_box() {
    let tenants = [
        TenantSpec::new("mattbox", "mattbox.losos.cfd", GOOD_TOKEN),
        TenantSpec::new("victim", "victim.losos.cfd", OTHER_TOKEN),
    ];
    let edge = Edge::start("graph-identity", &tenants).await;
    let (status, _) = edge
        .register("victim", "victim.losos.cfd", OTHER_TOKEN)
        .await;
    assert_eq!(status, 200);
    let queries = [
        r#"mutation { heartbeat(input: { appliance_id: "victim" }) { names } }"#,
        r#"mutation { heartbeat(input: { token: "x" }) { names } }"#,
        r#"mutation { deregister(appliance_id: "victim") }"#,
        r#"mutation { mine: deregister other: deregister(input: { appliance_id: "victim" }) }"#,
    ];
    let signed = who("mattbox", GOOD_TOKEN);
    for query in queries {
        let body = json!({ "query": query, "extensions": signed });
        let (status, said) = send(&edge, &body.to_string()).await;
        assert_eq!(status, 400, "{query}: {said}");
    }
    // As a variable it is refused too, before anything runs.
    let body = json!({
        "query": "mutation($input: HeartbeatInput!) { heartbeat(input: $input) { names } }",
        "variables": { "input": { "idle": true, "appliance_id": "victim" } },
        "extensions": signed,
    });
    assert_eq!(send(&edge, &body.to_string()).await.0, 400);
    // The victim is still on the edge.
    let victim = Twin::new(&edge, "victim", OTHER_TOKEN);
    assert_eq!(victim.same("/heartbeat", json!({})).await.0, 204);
    edge.shutdown().await;
}

#[test]
fn no_input_has_a_place_for_a_credential() {
    let text = EdgeGraph::text();
    assert!(!text.contains("appliance_id"));
    let inputs = text.split("\ninput ").skip(1);
    for input in inputs {
        let fields = input.split('}').next().unwrap_or_default();
        assert!(!fields.contains("\n  token"), "input {fields}");
    }
}
