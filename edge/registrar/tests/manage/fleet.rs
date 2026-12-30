//! One set of settings on every joined box: a stand-in box that keeps an
//! `overrides.nix` of two options, and the edge bringing it in step.

mod fleet_box;
mod official;
use fleet_box::Standin;

use serde_json::{json, Value};

use super::common::Edge;
use super::{get, key, start_with, TOKEN};

/// An edge with one box behind it.
struct Office {
    edge: Edge,
    key: String,
    standin: Standin,
}

impl Office {
    async fn start() -> Office {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let edge = start_with(None, Some((port, port)), None).await;
        let key = key(&edge);
        let (status, body) = edge
            .register("office-box", "office-box.example.test", TOKEN)
            .await;
        assert_eq!(status, 200, "{body}");
        let standin = Standin::serve(listener);
        Office { edge, key, standin }
    }

    async fn heartbeat(&self, managed: bool) {
        let beat = json!({ "appliance_id": "office-box", "token": TOKEN, "managed": managed });
        assert_eq!(self.edge.post("/heartbeat", beat).await.0, 204);
    }

    async fn read(&self, path: &str) -> Value {
        let (status, body) = get(&self.edge, path, Some(&self.key)).await;
        assert_eq!(status, 200, "{body}");
        serde_json::from_str(&body).unwrap()
    }

    async fn change(&self, path: &str, change: Value) -> (u16, String) {
        let url = format!("{}{path}", self.edge.base());
        let request = self.edge.client().post(url).bearer_auth(&self.key);
        let said = request.json(&change).send().await.unwrap();
        (said.status().as_u16(), said.text().await.unwrap())
    }

    /// The box's row, once it says `state`.
    async fn until(&self, state: &str) -> Value {
        let mut fleet = Value::Null;
        for _ in 0..400 {
            fleet = self.read("/manage/api/fleet").await;
            if fleet["boxes"][0]["state"] == state {
                return fleet;
            }
            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        }
        panic!("never {state}: {fleet}");
    }
}

#[tokio::test]
async fn a_box_that_joins_keeps_its_values_until_the_gateway_sets_one() {
    let office = Office::start().await;
    let empty = office.read("/manage/api/fleet").await;
    assert_eq!(empty, json!({ "options": [], "boxes": [] }));

    office.heartbeat(true).await;
    let fleet = office.until("inStep").await;
    assert_eq!(fleet["options"][0]["name"], "chat.enable");
    assert_eq!(fleet["options"][0]["set"], "true");
    assert_eq!(fleet["options"][0]["decided"], false);
    assert!(office.standin.posts().is_empty(), "nothing was sent");

    let set = json!({ "set": { "chat.enable": "false" } });
    let (status, body) = office.change("/manage/api/fleet", set.clone()).await;
    assert_eq!(status, 200, "{body}");
    let fleet = office.until("waiting").await;
    assert_eq!(fleet["options"][0]["decided"], true);
    assert_eq!(fleet["options"][0]["set"], "false");
    let by = json!({ "chat.enable": "manage-key" });
    let sent = json!({ "set": set["set"], "by": by });
    assert_eq!(office.standin.posts(), [sent]);
    assert_eq!(office.standin.token(), TOKEN);

    let kept = std::fs::read_to_string(office.edge.dir().join("fleet.json")).unwrap();
    assert!(kept.contains("chat.enable"), "{kept}");
    office.edge.shutdown().await;
}

#[tokio::test]
async fn a_box_that_left_is_offline_and_is_sent_nothing() {
    let office = Office::start().await;
    office.heartbeat(true).await;
    office.until("inStep").await;
    office.heartbeat(false).await;
    office.until("offline").await;
    let set = json!({ "set": { "chat.enable": "false" } });
    assert_eq!(office.change("/manage/api/fleet", set).await.0, 200);
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    assert_eq!(office.standin.posts(), [] as [Value; 0]);

    // It takes the settings over when it is back.
    office.heartbeat(true).await;
    let own = json!({ "set": { "hostName": "\"desk\"" } });
    let path = "/manage/api/fleet/boxes/office-box";
    let (status, body) = office.change(path, own).await;
    assert_eq!(status, 200, "{body}");
    office.until("waiting").await;
    let by = json!({ "chat.enable": "manage-key", "hostName": "manage-key" });
    let both = json!({ "chat.enable": "false", "hostName": "\"desk\"" });
    let both = json!({ "set": both, "by": by });
    assert_eq!(office.standin.posts(), [both]);
    office.edge.shutdown().await;
}

#[tokio::test]
async fn a_box_that_refuses_says_why_and_is_not_asked_again() {
    let office = Office::start().await;
    office.heartbeat(true).await;
    office.until("inStep").await;
    let bad = json!({ "set": { "chat.enable": "maybe" } });
    assert_eq!(office.change("/manage/api/fleet", bad).await.0, 200);
    let fleet = office.until("failed").await;
    let why = "losos.chat.enable must be true or false";
    assert_eq!(fleet["boxes"][0]["message"], why);
    // Another round with the same settings, set off by a change that is
    // none for this box.
    let same = json!({ "clear": ["cloud.trashDays"] });
    assert_eq!(office.change("/manage/api/fleet", same).await.0, 200);
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    office.until("failed").await;
    assert_eq!(office.standin.posts().len(), 1);
    office.edge.shutdown().await;
}

#[tokio::test]
async fn what_no_box_offers_is_refused_and_the_key_is_needed() {
    let office = Office::start().await;
    assert_eq!(get(&office.edge, "/manage/api/fleet", None).await.0, 401);
    office.heartbeat(true).await;
    office.until("inStep").await;
    for (path, set, expected) in [
        (
            "/manage/api/fleet",
            json!({ "upgradeFlakeUri": "\"x\"" }),
            400,
        ),
        ("/manage/api/fleet", json!({ "hostName": "\"x\"" }), 400),
        (
            "/manage/api/fleet/boxes/nobody",
            json!({ "hostName": "\"x\"" }),
            404,
        ),
    ] {
        let (status, body) = office.change(path, json!({ "set": set })).await;
        assert_eq!(status, expected, "{body}");
    }
    assert!(!office.edge.dir().join("fleet.json").exists());
    office.edge.shutdown().await;
}

#[tokio::test]
async fn the_settings_are_the_same_through_graphql() {
    let office = Office::start().await;
    office.heartbeat(true).await;
    office.until("inStep").await;
    let query = "mutation($input: FleetSetInput!) { fleetSet(input: $input) {
        options { name group editor { kind } nixType description danger readOnly set decided mixed perBox }
        boxes { id state own } } }";
    let input = json!({ "set": { "chat.enable": null } });
    let asked = json!({ "query": query, "variables": { "input": input } });
    let (status, body) = office.change("/manage/api/graphql", asked).await;
    assert_eq!(status, 200, "{body}");
    let said: Value = serde_json::from_str(&body).unwrap();
    assert!(said.get("errors").is_none(), "{said}");
    let row = &said["data"]["fleetSet"]["options"][0];
    assert_eq!(row["decided"], true, "{said}");
    assert_eq!(row["set"], Value::Null);
    office.until("waiting").await;
    let by = json!({ "chat.enable": "manage-key" });
    let sent = json!({ "set": { "chat.enable": null }, "by": by });
    assert_eq!(office.standin.posts(), [sent]);
    office.edge.shutdown().await;
}
