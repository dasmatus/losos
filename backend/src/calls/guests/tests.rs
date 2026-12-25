//! Tests of `guests`.

use super::*;

use crate::edge_call::fake_curl::{Called, FakeCurl};
use crate::edge_call::recorder::Recorder;
use serde_json::json;

/// A call and an invite into it.
struct Ids;

impl Ids {
    fn call() -> &'static str {
        "0123456789abcdef0123456789abcdef"
    }

    fn invite() -> &'static str {
        "fedcba9876543210fedcba9876543210"
    }

    /// The link the edge makes for them.
    fn link() -> String {
        let (call, invite) = (Ids::call(), Ids::invite());
        format!("https://mattbox.example/calls/guest/?call={call}&invite={invite}")
    }

    async fn ask(curl: &FakeCurl) -> anyhow::Result<String> {
        let edge = Edge {
            registrar: "https://register.example/".into(),
            id: "mattbox".into(),
            token_file: curl.holding("token", "secret-token\n"),
            curl: curl.path(),
        };
        edge.link(Ids::call(), Ids::invite()).await
    }
}

#[test]
fn only_a_link_to_this_call_on_a_plain_host_passes() {
    let (call, invite) = (Ids::call(), Ids::invite());
    let good = format!("https://mattbox.losos.cfd/calls/guest/?call={call}&invite={invite}");
    let link = GuestLink { call, invite };
    link.check(&good).unwrap();
    for bad in [
        format!("http://mattbox.losos.cfd/calls/guest/?call={call}&invite={invite}"),
        format!("https://evil.example@mattbox/calls/guest/?call={call}&invite={invite}"),
        format!("https://mattbox.losos.cfd/calls/guest/?call={invite}&invite={call}"),
        format!("https://mattbox.losos.cfd/calls/guest/?call={call}&invite={invite}#x"),
        format!("https://mattbox.losos.cfd/other/?call={call}&invite={invite}"),
        "javascript:alert(1)".to_string(),
    ] {
        assert!(link.check(&bad).is_err(), "{bad}");
    }
}

#[tokio::test]
async fn a_new_edge_makes_the_link_over_graphql() {
    let said = json!({ "data": { "callGuestLink": { "url": Ids::link() } } });
    let curl = FakeCurl::new().answers(Called::Graph, 200, &said.to_string());
    assert_eq!(Ids::ask(&curl).await.unwrap(), Ids::link());
    assert_eq!(curl.times(Called::Route), 0);
    assert!(!curl.told(Called::Graph).contains("secret-token"));
}

#[tokio::test]
async fn an_old_edge_makes_it_on_the_route_with_the_token_on_stdin() {
    let said = json!({ "url": Ids::link() }).to_string();
    let curl = FakeCurl::new()
        .answers(Called::Graph, 404, "")
        .answers(Called::Route, 200, &said);
    assert_eq!(Ids::ask(&curl).await.unwrap(), Ids::link());
    let body = json!({
        "appliance_id": "mattbox", "token": "secret-token",
        "call": Ids::call(), "invite": Ids::invite(),
    });
    assert_eq!(curl.given(Called::Route), body);
    let told = curl.told(Called::Route);
    assert!(!told.contains("secret-token"), "{told}");
    assert!(told.contains("https://register.example/calls/guest-link"));
}

#[tokio::test]
async fn a_silent_edge_is_asked_once_and_a_refusal_is_told() {
    let curl = FakeCurl::new().answers(Called::Route, 200, "{}");
    assert!(Ids::ask(&curl).await.is_err());
    assert_eq!(curl.times(Called::Route), 0);

    let curl = FakeCurl::new().answers(Called::Graph, 503, "official edges only");
    let why = Ids::ask(&curl).await.unwrap_err().to_string();
    assert_eq!(why, "the edge answered 503 official edges only");
}

#[tokio::test]
async fn the_schema_takes_what_the_box_sends() {
    let body = json!({ "call": Ids::call(), "invite": Ids::invite() });
    Recorder::takes("POST", "/calls/guest-link", Some(body)).await;
}
