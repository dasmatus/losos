use serde_json::{json, Value};

use crate::http::routes_store::graph::test_box::TestBox;
use crate::people::{ADMINS, OWNER};
use crate::ring_crypto::RingCrypto;
use crate::setup::Secret;
use losos_sign_in_core::token::Token;

/// The argon2id hash of a password made for this run, which this box's own
/// people file made.
fn hash(here: &TestBox) -> String {
    let fresh = Token::fresh(&RingCrypto).unwrap().expose().to_string();
    let people = &here.api().people;
    people
        .add("made", "Made", "", &Secret::new(&fresh), &[])
        .unwrap();
    let (_, hash) = people.with_hash("made").unwrap().unwrap();
    people.remove("made", None).unwrap();
    hash
}

/// A joined box with its owner on it.
fn joined(name: &str) -> TestBox {
    let here = TestBox::joined(name);
    let fresh = Token::fresh(&RingCrypto).unwrap().expose().to_string();
    let people = &here.api().people;
    people
        .add("matus", "Matus", "", &Secret::new(&fresh), &[ADMINS, OWNER])
        .unwrap();
    here
}

fn set(hash: &str) -> Value {
    let eva = json!({
        "displayName": "Eva K", "groups": ["losos-backup"], "password": hash, "passwordAt": 7,
    });
    json!({ "digest": "one", "set": { "people": { "eva": eva }, "rules": { "passwordDays": 90 } } })
}

async fn take(here: &TestBox, headers: &[(String, String)], set: &Value) -> (u16, Value) {
    here.send(headers, "/api/people/managed", set).await
}

#[actix_web::test]
async fn the_gateways_set_adds_its_people_and_rules() {
    let here = joined("shared-take");
    let (status, answer) = take(&here, &TestBox::edge(), &set(&hash(&here))).await;
    assert_eq!(status, 200, "{answer}");
    let api = here.api();
    assert_eq!(api.people.shared_names().unwrap(), ["eva"]);
    assert_eq!(api.login.password_at("eva"), 7);
    assert_eq!(api.login.rules().password_days(), 90);
    let left = api.people.taken_over().unwrap().unwrap();
    assert_eq!(left.digest(), "one");
    let names = api.people.list().unwrap();
    let names: Vec<_> = names.iter().map(|one| one.name().clone()).collect();
    assert_eq!(names, ["eva", "matus"]);
}

#[actix_web::test]
async fn nobody_else_sends_a_set() {
    let here = joined("shared-others");
    let set = set(&hash(&here));
    let spare = [("Authorization", format!("Bearer {}", "0".repeat(64)))];
    let owner = [("Remote-User", "matus".to_string())];
    for who in [spare, owner] {
        let who = who.map(|(name, value)| (name.to_string(), value));
        let (status, answer) = take(&here, &who, &set).await;
        assert_eq!(status, 403, "{answer}");
    }
    let (status, _) = take(&here, &TestBox::edge_with("another-token"), &set).await;
    assert_eq!(status, 401);
    assert_eq!(here.api().people.shared_names().unwrap(), [] as [String; 0]);
}

#[actix_web::test]
async fn a_box_that_left_keeps_the_people_as_its_own() {
    let here = joined("shared-left");
    let (status, answer) = take(&here, &TestBox::edge(), &set(&hash(&here))).await;
    assert_eq!(status, 200, "{answer}");
    super::SharedPeopleRoutes::release(here.api());
    assert_eq!(here.api().people.shared_names().unwrap(), ["eva"]);

    let state = json!({ "mode": "local", "sharing": false }).to_string();
    std::fs::write(here.dir().join("state.json"), state).unwrap();
    super::SharedPeopleRoutes::release(here.api());
    assert_eq!(here.api().people.shared_names().unwrap(), [] as [String; 0]);
    assert_eq!(here.api().people.list().unwrap().len(), 2);
}
