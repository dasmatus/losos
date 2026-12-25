//! What the page changes, through GraphQL: the uplink, the cluster, a box
//! forgotten and a settings draft.

use serde_json::{json, Value};

use super::{common, Gateway};

impl Gateway {
    /// The one error of `query`, as its words and its status.
    async fn refusal(&self, query: &str, variables: Value) -> (String, Value) {
        let said = self.ask(query, variables).await;
        let error = &said["errors"][0];
        let words = error["message"].as_str().unwrap().to_string();
        (words, error["extensions"]["status"].clone())
    }
}

#[tokio::test]
async fn the_uplink_is_set_and_cleared() {
    let gateway = Gateway::start().await;
    let set = "mutation($input: UplinkInput!) { uplinkSet(input: $input) { set } }";
    let mut input = json!({
        "id": "acme",
        "token": "hub-token",
        "registrarUrl": "https://register.example.test",
        "tunnelEndpoint": "relay",
    });
    let refused = gateway.refusal(set, json!({ "input": input })).await;
    let words = "the tunnel endpoint must be host:port".to_string();
    assert_eq!(refused, (words, json!(400)));
    let file = gateway.edge().dir().join("edge/uplink.json");
    assert!(!file.exists());

    input["tunnelEndpoint"] = json!("relay.example.test:2333");
    let said = gateway
        .field("uplinkSet", set, json!({ "input": input }))
        .await;
    assert_eq!(said, json!({ "set": true }));
    let token = std::fs::read_to_string(gateway.edge().dir().join("edge/uplink.token")).unwrap();
    assert_eq!(token, "hub-token");
    let view = gateway.same_gateway().await;
    assert_eq!(view["uplink"]["set"]["id"], "acme", "{view}");

    let clear = "mutation { uplinkClear { set } }";
    let said = gateway.field("uplinkClear", clear, json!({})).await;
    assert_eq!(said, json!({ "set": false }));
    assert!(!file.exists());
    gateway.shutdown().await;
}

#[tokio::test]
async fn a_cluster_is_started_once_and_left() {
    let gateway = Gateway::start().await;
    let set = "mutation($input: ClusterInput!) {
        clusterSet(input: $input) { name member secret url } }";
    let office = json!({ "input": { "name": "office" } });
    let made = gateway.field("clusterSet", set, office.clone()).await;
    assert_eq!(made["url"], "http://gw-a.local:8443");
    let view = gateway.same_gateway().await;
    assert_eq!(view["cluster"]["joined"]["secret"], made["secret"]);

    let refused = gateway.refusal(set, office).await;
    let words = "this edge gateway is in the cluster office already: leave it first";
    assert_eq!(refused, (words.to_string(), json!(409)));

    let leave = "mutation { clusterLeave { joined { name } } }";
    let said = gateway.field("clusterLeave", leave, json!({})).await;
    assert_eq!(said, json!({ "joined": null }));
    assert!(!gateway.edge().dir().join("edge/cluster.json").exists());
    gateway.shutdown().await;
}

#[tokio::test]
async fn a_box_is_forgotten_once() {
    let gateway = Gateway::start().await;
    let (status, body) = gateway
        .edge()
        .register("newbox", "newbox.example.test", common::GOOD_TOKEN)
        .await;
    assert_eq!(status, 200, "{body}");
    let view = gateway.same_gateway().await;
    assert_eq!(view["enrolled"], json!(["newbox"]));

    let forget = "mutation($id: String!) { boxForget(id: $id) { forgotten } }";
    let newbox = json!({ "id": "newbox" });
    let said = gateway.field("boxForget", forget, newbox.clone()).await;
    assert_eq!(said, json!({ "forgotten": "newbox" }));
    let refused = gateway.refusal(forget, newbox).await;
    let words = "that box is not enrolled here".to_string();
    assert_eq!(refused, (words, json!(404)));
    let refused = gateway.refusal(forget, json!({ "id": "a/../b" })).await;
    assert_eq!(refused, ("not a box id".to_string(), json!(400)));
    gateway.shutdown().await;
}

#[tokio::test]
async fn a_settings_draft_is_the_routes_own() {
    let gateway = Gateway::start().await;
    let old = json!({ "version": 1,
        "passport": { "statement": "s", "signature": "g", "key": "k" },
        "fees": { "losos_bps": 200, "owner_bps": 200, "losos": {} } });
    let measured = gateway.edge().dir().join("gateway/measured-settings.json");
    std::fs::write(&measured, old.to_string()).unwrap();

    let draft =
        "mutation($input: SettingsDraftInput!) { settingsDraft(input: $input) { settings } }";
    let input = json!({ "edge": { "heartbeat_ttl_secs": 600, "market": { "fee_bps": 50 } } });
    let said = gateway
        .field("settingsDraft", draft, json!({ "input": input }))
        .await;
    let url = format!(
        "{}/manage/api/gateway/settings/draft",
        gateway.edge().base()
    );
    let request = gateway.edge().client().post(url).bearer_auth(gateway.key());
    let route: Value = request
        .json(&input)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(said, route);
    let file: Value = serde_json::from_str(said["settings"].as_str().unwrap()).unwrap();
    assert_eq!(file["edge"], input["edge"]);
    assert_eq!(file["fees"], old["fees"]);

    let high = json!({ "input": { "edge": { "market": { "fee_bps": 5000 } } } });
    let refused = gateway.refusal(draft, high).await;
    let words = "the market fee must be at most 1000 basis points (10%)".to_string();
    assert_eq!(refused, (words, json!(400)));
    gateway.shutdown().await;
}
