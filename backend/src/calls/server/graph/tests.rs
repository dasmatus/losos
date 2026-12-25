use std::collections::BTreeSet;
use std::sync::Arc;

use actix_web::test::{self, TestRequest};
use actix_web::{web, App};
use serde_json::{json, Value};
use tokio::sync::mpsc;

use super::Caller;
use crate::calls::admit::{CallId, Refusal, UserId};
use crate::calls::person::Login;
use crate::calls::rings::Sign;
use crate::calls::rooms::Rooms;
use crate::calls::server::State;
use crate::calls::sfu::Command;

/// The id of the one call there is.
fn call_id() -> &'static str {
    "0123456789abcdef0123456789abcdef"
}

/// A homeserver where a token belongs to one person, and only eva is in the
/// room.
struct House;

impl Rooms for House {
    fn joined(&self, _: &str, person: &UserId, token: &str) -> Result<BTreeSet<UserId>, Refusal> {
        if person.as_str() != format!("@{token}:b") {
            return Err(Refusal::Unauthenticated);
        }
        if token != "eva" {
            return Err(Refusal::NotInRoom);
        }
        Ok(BTreeSet::from([person.clone()]))
    }

    fn sign(&self, _: &str, _: &UserId, _: &str) -> Result<Option<Sign>, Refusal> {
        Ok(None)
    }
}

/// The SFU's loop as far as these questions go: every room is already in a
/// call, and it writes down who declined.
async fn sfu(mut commands: mpsc::Receiver<Command>, declined: mpsc::UnboundedSender<String>) {
    while let Some(command) = commands.recv().await {
        match command {
            Command::Create { reply, .. } => {
                let _ = reply.send(Ok((CallId(call_id().into()), false)));
            }
            Command::Decline { user, .. } => {
                let _ = declined.send(user.to_string());
            }
            _ => {}
        }
    }
}

/// Asks as `name`, and says who declined a call by it.
async fn ask(name: &str, query: &str) -> (u16, Value, Option<String>) {
    let (commands, heard) = mpsc::channel(4);
    let (declined, mut said) = mpsc::unbounded_channel();
    actix_web::rt::spawn(sfu(heard, declined));
    let state = State {
        commands,
        resolve: Arc::new(Login {
            server_name: "b".into(),
        }),
        rooms: Arc::new(House),
        ffmpeg: None,
        edge: None,
        graph: Caller::schema().unwrap(),
    };
    let app = App::new()
        .app_data(web::Data::new(state))
        .configure(State::routes);
    let app = test::init_service(app).await;
    let request = TestRequest::post()
        .uri("/calls/api/graphql")
        .insert_header(("Remote-User", name))
        .set_json(json!({ "query": query }));
    let response = test::call_service(&app, request.to_request()).await;
    let status = response.status().as_u16();
    let body = test::read_body_json(response).await;
    drop(app);
    (status, body, said.recv().await)
}

fn start(token: &str) -> String {
    format!(
        r#"mutation {{ startCall(input: {{ room: "!r:b", token: "{token}", video: true }}) {{ call created }} }}"#
    )
}

#[actix_web::test]
async fn nobody_named_is_refused() {
    let (status, body, _) = ask("", "{ calls { ready } }").await;
    assert_eq!((status, body), (401, json!({ "error": "unauthenticated" })));
}

#[actix_web::test]
async fn a_box_with_calls_says_so() {
    let (status, body, _) = ask("eva", "{ calls { ready } }").await;
    let ready = json!({ "data": { "calls": { "ready": true } } });
    assert_eq!((status, body), (200, ready));
}

#[actix_web::test]
async fn a_start_joins_the_rooms_call() {
    let (_, body, _) = ask("eva", &start("eva")).await;
    let started = json!({ "data": { "startCall": { "call": call_id(), "created": false } } });
    assert_eq!(body, started);
}

#[actix_web::test]
async fn only_someone_in_the_room_starts_its_call_with_their_own_token() {
    for (name, token, code, status) in [
        ("matus", "matus", "notInRoom", 403),
        ("matus", "eva", "unauthenticated", 401),
    ] {
        let (_, body, _) = ask(name, &start(token)).await;
        let error = &body["errors"][0];
        assert_eq!(error["message"], code, "{body}");
        assert_eq!(error["extensions"]["status"], status, "{body}");
    }
}

#[actix_web::test]
async fn a_decline_is_the_persons_own() {
    let call = call_id();
    let decline = format!(r#"mutation {{ declineCall(input: {{ call: "{call}" }}) {{ call }} }}"#);
    let (_, body, said) = ask("eva", &decline).await;
    assert_eq!(
        body,
        json!({ "data": { "declineCall": { "call": call_id() } } })
    );
    assert_eq!(said.as_deref(), Some("@eva:b"));
}

#[actix_web::test]
async fn without_an_official_edge_there_is_no_guest_link() {
    let call = call_id();
    let invite =
        format!(r#"mutation {{ inviteGuest(input: {{ call: "{call}", pid: 1 }}) {{ url }} }}"#);
    let (_, body, _) = ask("eva", &invite).await;
    assert_eq!(body["errors"][0]["message"], "noEdge", "{body}");
}
