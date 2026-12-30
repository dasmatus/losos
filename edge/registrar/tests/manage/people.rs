//! One set of people on every joined box, through the page's own routes.

use reqwest::Method;
use serde_json::{json, Value};

#[path = "people_box.rs"]
mod people_box;
use people_box::PeopleBox;

use super::super::common::Edge;
use super::super::{key, start_with, TOKEN};

/// An edge with one joined box behind it.
struct Office {
    edge: Edge,
    key: String,
    here: PeopleBox,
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
        let here = PeopleBox::serve(listener);
        let beat = json!({ "appliance_id": "office-box", "token": TOKEN, "managed": true });
        assert_eq!(edge.post("/heartbeat", beat).await.0, 204);
        let office = Office { edge, key, here };
        office
            .until(|page| page["boxes"][0]["state"] == "inStep")
            .await;
        office
    }

    async fn ask(&self, method: Method, path: &str, body: Value) -> (u16, Value) {
        let url = format!("{}/manage/api{path}", self.edge.base());
        let request = self.edge.client().request(method, url);
        let request = request.bearer_auth(&self.key).json(&body);
        let said = request.send().await.unwrap();
        (said.status().as_u16(), said.json().await.unwrap())
    }

    async fn post(&self, path: &str, body: Value) -> Value {
        let (status, said) = self.ask(Method::POST, path, body).await;
        assert_eq!(status, 200, "{path}: {said}");
        said
    }

    /// The page, once `holds` is true of it.
    async fn until(&self, holds: impl Fn(&Value) -> bool) -> Value {
        let mut page = Value::Null;
        for _ in 0..400 {
            // Any change of the settings sends the keeper out again.
            let wake = json!({ "clear": ["cloud.trashDays"] });
            self.ask(Method::POST, "/fleet", wake).await;
            page = self.ask(Method::GET, "/people", Value::Null).await.1;
            if holds(&page) {
                return page;
            }
            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        }
        panic!("never so: {page}");
    }

    async fn add_eva(&self) {
        let eva = json!({ "name": "eva", "displayName": "Eva K",
            "password": "Correct-horse-42", "groups": ["losos-apps"] });
        self.post("/people", eva).await;
        self.until(|_| !self.here.set()["people"]["eva"].is_null())
            .await;
    }
}

#[tokio::test]
async fn a_box_that_joins_keeps_its_people_until_the_gateway_has_some() {
    let office = Office::start().await;
    assert!(office.here.set().is_null(), "nothing was sent");
    let page = office.ask(Method::GET, "/people", Value::Null).await.1;
    assert_eq!(page["people"], json!([]));
    assert_eq!(page["elsewhere"][0]["owner"], true);
    assert_eq!(page["elsewhere"][1]["name"], "mina");

    office.add_eva().await;
    let eva = &office.here.set()["people"]["eva"];
    assert_eq!(eva["groups"], json!(["losos-apps"]));
    let hash = eva["password"].as_str().unwrap();
    assert!(hash.starts_with("$argon2id$"), "{hash}");
    assert_eq!(office.here.by(), "manage-key");
    let page = office.ask(Method::GET, "/people", Value::Null).await.1;
    assert!(!page.to_string().contains("argon2id"), "{page}");

    let (status, _) = office.ask(Method::DELETE, "/people/eva", json!({})).await;
    assert_eq!(status, 200);
    office
        .until(|_| office.here.set()["people"] == json!({}))
        .await;
    office.edge.shutdown().await;
}

#[tokio::test]
async fn a_password_set_on_a_box_goes_to_the_others() {
    let office = Office::start().await;
    office.add_eva().await;
    office.here.eva_sets("her own", 9_999_999_999);
    office
        .until(|_| office.here.set()["people"]["eva"]["password"] == "her own")
        .await;
    assert_eq!(office.here.by(), "eva");
    office.edge.shutdown().await;
}

#[tokio::test]
async fn an_account_of_one_box_goes_on_every_box() {
    let office = Office::start().await;
    let from = json!({ "box": "office-box" });
    let page = office.post("/people/mina/adopt", from.clone()).await;
    assert_eq!(page["people"][0]["groups"], json!(["losos-apps"]));
    office
        .until(|_| office.here.set()["people"]["mina"]["password"] == "hash of mina")
        .await;
    let (status, _) = office.ask(Method::POST, "/people/nobody/adopt", from).await;
    assert_eq!(status, 404);
    office.edge.shutdown().await;
}

#[tokio::test]
async fn new_passwords_keep_the_gateways_rules() {
    let office = Office::start().await;
    let script = r#"rule "At least 16 characters" { password.len() >= 16 }"#;
    let short = json!({ "script": script, "example": "Correct-horse-4" });
    let (status, said) = office.ask(Method::POST, "/password-rules", short).await;
    assert_eq!(status, 400, "{said}");
    let long = json!({ "script": script, "example": "Correct-horse-42" });
    let page = office.post("/password-rules", long).await;
    assert_eq!(page["rules"]["passwords"], script);
    assert_eq!(page["rules"]["twoFactor"], Value::Null);

    let eva = json!({ "name": "eva", "password": "Correct-42" });
    let (status, said) = office.ask(Method::POST, "/people", eva).await;
    assert_eq!(status, 400, "{said}");
    let both = json!({ "twoFactor": true, "passwordDays": 90 });
    office.post("/rules", both).await;
    office
        .until(|_| office.here.set()["rules"]["passwordDays"] == 90)
        .await;
    let (status, _) = office
        .ask(
            Method::GET,
            "/boxes/office-box/api/people/managed/mina",
            Value::Null,
        )
        .await;
    assert_eq!(status, 400, "the page never reads a hash");
    office.edge.shutdown().await;
}
