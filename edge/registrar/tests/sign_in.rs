//! The sign-in address (`losos_registrar::sign_in`) over a real edge: what a
//! heartbeat is asked for, where a name leads, and what the app is told.

pub mod common;

use common::{Edge, TenantSpec};
use losos_registrar::sign_in::{Digest, SignInOpts};
use serde_json::{json, Value};

/// An edge with the boxes `home` and `office`, both registered.
async fn edge(boxes: Option<&'static str>) -> Edge {
    let tenants = [
        TenantSpec::new(
            "id-home",
            "home.losos.cfd",
            "home-token-0123456789abcdef0123456789",
        ),
        TenantSpec::new(
            "id-office",
            "office.losos.cfd",
            "office-token-0123456789abcdef0123456789",
        ),
    ];
    let tweak: common::Tweak =
        Box::new(move |opts, _| opts.set_sign_in(boxes.map(SignInOpts::new)));
    let edge = Edge::start_custom("sign-in", &tenants, tweak).await;
    for name in ["home", "office"] {
        let (status, _) = edge
            .register(
                &format!("id-{name}"),
                &format!("{name}.losos.cfd"),
                &format!("{name}-token-0123456789abcdef0123456789"),
            )
            .await;
        assert_eq!(status, 200);
    }
    edge
}

/// One heartbeat of `name`'s, with its accounts in the digests a box sends.
async fn beat(edge: &Edge, name: &str, people: &[&str]) -> (u16, String) {
    let token = format!("{name}-token-0123456789abcdef0123456789");
    let people: Vec<String> = people
        .iter()
        .map(|who| Digest::account(&token, who))
        .collect();
    let body = json!({
        "appliance_id": format!("id-{name}"),
        "token": token,
        "load": 5,
        "sign_in": { "lan": name, "people": people },
    });
    edge.post("/heartbeat", body).await
}

async fn sent_to(edge: &Edge, name: &str) -> Value {
    let (status, body) = edge.post("/sign-in/find", json!({ "name": name })).await;
    assert_eq!(status, 200, "{body}");
    serde_json::from_str(&body).expect("JSON")
}

#[tokio::test]
async fn a_name_leads_to_its_box() {
    let edge = edge(Some("all")).await;
    let (_, asked) = edge
        .heartbeat("id-home", "home-token-0123456789abcdef0123456789")
        .await;
    assert!(asked.contains("\"signIn\":true"), "{asked}");
    assert_eq!(
        edge.post("/sign-in/find", json!({ "name": "anna" }))
            .await
            .0,
        503
    );
    beat(&edge, "home", &["anna"]).await;
    beat(&edge, "office", &["peter"]).await;
    // The test calls 127.0.0.1, which is on the edge's own network.
    assert_eq!(
        sent_to(&edge, "Peter").await,
        json!({ "name": "office", "url": "https://office.local/" })
    );
    assert_eq!(sent_to(&edge, "anna").await["name"], "home");
    let nobody = sent_to(&edge, "nobody").await;
    assert_eq!(sent_to(&edge, "nobody").await, nobody);
    let (status, _) = edge.post("/sign-in/find", json!({ "name": " " })).await;
    assert_eq!(status, 400);
    edge.shutdown().await;
}

#[tokio::test]
async fn the_app_learns_which_of_its_boxes_are_here() {
    let edge = edge(Some("all")).await;
    beat(&edge, "home", &[]).await;
    let asked = json!({ "names": ["home", "stranger", "office"] });
    let (status, body) = edge.post("/sign-in/boxes", asked).await;
    assert_eq!((status, body.as_str()), (200, r#"{"names":["home"]}"#));
    edge.shutdown().await;
}

#[tokio::test]
async fn the_page_leads_on_to_the_box() {
    let edge = edge(Some("all")).await;
    beat(&edge, "home", &["anna"]).await;
    let client = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .expect("a client");
    let address = format!("{}/sign-in", edge.base());
    let page = client
        .get(&address)
        .header("Accept-Language", "sk")
        .send()
        .await
        .expect("the page");
    assert_eq!(page.status(), 200);
    assert!(page.text().await.expect("text").contains("lang=\"sk\""));
    for (host, target) in [
        ("losos-edge.local:8443", "https://home.local/"),
        ("192.168.1.4", "https://home.local/"),
        ("register.losos.cfd", "https://home.losos.cfd/cloud/"),
    ] {
        let sent = client
            .post(&address)
            .header("Host", host)
            .form(&[("name", "anna")])
            .send()
            .await
            .expect("an answer");
        assert_eq!(sent.status(), 303, "{host}");
        assert_eq!(sent.headers()["location"], target, "{host}");
    }
    edge.shutdown().await;
}

#[tokio::test]
async fn an_edge_without_it_asks_for_nothing() {
    let edge = edge(None).await;
    assert_eq!(beat(&edge, "home", &["anna"]).await.0, 200);
    assert_eq!(
        edge.post("/sign-in/find", json!({ "name": "anna" }))
            .await
            .0,
        404
    );
    edge.shutdown().await;
}
