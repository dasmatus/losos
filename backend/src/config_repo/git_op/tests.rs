use losos_graph::{Answer, Asked, Call, Carried, Carrier, Payload, Schema};
use std::sync::{Arc, Mutex};

use super::*;

/// Writes down the calls a request makes, and refuses each.
#[derive(Clone, Default)]
struct Calls(Arc<Mutex<Vec<Call>>>);

impl Carrier for Calls {
    fn carry(&self, call: Call) -> Carried {
        self.0.lock().unwrap().push(call);
        let body = json!({ "error": "asked" });
        Box::pin(async move { Answer::new(418, body) })
    }
}

fn schema() -> Schema {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/src/forge/graph/schema");
    let texts = std::fs::read_dir(folder).unwrap().map(|file| {
        let path = file.unwrap().path();
        std::fs::read_to_string(path).unwrap()
    });
    Schema::parse(&texts.collect::<Vec<_>>().join("\n")).unwrap()
}

fn user(admin: Option<bool>) -> GitOp {
    GitOp::EnsureUser {
        login: "notshared".into(),
        full_name: "Jana Novak".into(),
        email: String::new(),
        admin,
    }
}

fn repo() -> GitOp {
    GitOp::EnsureRepo {
        owner: "notshared".into(),
        name: "losos-config".into(),
        branch: "main".into(),
    }
}

fn search(login: &str) -> GitOp {
    GitOp::SearchRepos {
        login: login.into(),
        query: "notes & todo".into(),
        limit: 8,
    }
}

fn token() -> GitOp {
    GitOp::CreateToken {
        login: "notshared".into(),
        name: "LosOS on laptop".into(),
    }
}

fn room() -> GitOp {
    GitOp::SetChatRoom {
        login: "eva".into(),
        owner: "eva".into(),
        name: "site".into(),
        room: String::new(),
    }
}

/// The one call `op` makes of the real schema.
async fn call(op: &GitOp) -> Call {
    let calls = Calls::default();
    let asked = Asked::from_post(Some("application/json"), op.body().as_bytes()).unwrap();
    let response = schema().run(asked, Box::new(calls.clone())).await;
    let said = serde_json::to_value(response).unwrap();
    assert_eq!(said["errors"][0]["message"], "asked", "{op:?}: {said}");
    let made = calls.0.lock().unwrap();
    assert_eq!(made.len(), 1, "{op:?}");
    made[0].clone()
}

#[tokio::test]
async fn every_request_fits_the_schema_and_reaches_its_route() {
    let app = GitOp::EnsureAppRepo {
        owner: "notshared".into(),
        name: "app-notes".into(),
    };
    let as_eva = GitOp::RepoAs {
        login: "eva".into(),
        owner: "eva".into(),
        name: "site".into(),
    };
    let list = GitOp::ListRepos {
        login: "eva".into(),
    };
    for (op, route) in [
        (user(None), "PUT /api/v1/admin/users/notshared"),
        (
            repo(),
            "PUT /api/v1/admin/users/notshared/repos/losos-config",
        ),
        (app, "PUT /api/v1/admin/users/notshared/repos/app-notes"),
        (list, "GET /api/v1/users/eva/repos"),
        (
            search("eva"),
            "GET /api/v1/repos/search?q=notes%20%26%20todo&limit=8",
        ),
        (token(), "POST /api/v1/admin/users/notshared/tokens"),
        (as_eva, "GET /api/v1/repos/eva/site"),
        (room(), "PATCH /api/v1/repos/eva/site"),
    ] {
        let made = call(&op).await;
        assert_eq!(format!("{} {}", made.method(), made.target()), route);
    }
}

#[tokio::test]
async fn what_is_not_said_is_not_sent() {
    let sent = |payload| match payload {
        Payload::Json(input) => input,
        other => panic!("{other:?}"),
    };
    let input = sent(call(&user(None)).await.payload().clone());
    assert_eq!(
        input,
        json!({ "full_name": "Jana Novak", "email": "" }),
        "an unsaid admin flag is left as it is"
    );
    let input = sent(call(&user(Some(true))).await.payload().clone());
    assert_eq!(input["admin"], true);
    let input = sent(call(&room()).await.payload().clone());
    assert_eq!(input, json!({ "chat_room": "" }), "empty unlinks it");
}

#[test]
fn repositories_are_private_and_tokens_replace() {
    let input = &repo().variables()["input"];
    assert_eq!(input["private"], true, "the tunnel publishes /repos/");
    assert_eq!(input["default_branch"], "main");
    let input = &token().variables()["input"];
    assert_eq!(input["replace"], true);
    assert_eq!(input["scopes"], json!(crate::devices::GIT_SCOPES));
}

#[test]
fn only_a_plain_login_travels_in_the_header() {
    assert_eq!(search("eva").acting_as(), Some("eva"));
    assert_eq!(search("eva\r\nX-Evil: 1").acting_as(), None);
    assert_eq!(repo().acting_as(), None);
    assert_eq!(repo().key(), "adminRepoEnsure notshared/losos-config");
}
