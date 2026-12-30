//! The files sent with issues: who may send one, who may fetch it, and as
//! what it comes back.

use actix_web::http::{header, StatusCode};
use actix_web::test::TestRequest;
use serde_json::{json, Value};

use super::test_app::{Reply, TestBox};
use crate::forge::test_box::admin_token;

/// A project only Eva and Bob see.
struct Issues {
    on: TestBox,
}

impl Issues {
    async fn at(dir: &std::path::Path) -> Issues {
        let on = TestBox::at(dir, true);
        let make = "mutation($input: ProjectInput!) { projectCreate(input: $input) { key } }";
        on.data(make, json!({ "input": { "name": "Notes", "key": "NOT" } }))
            .await;
        let join = "mutation($input: MemberInput!) {
            memberSet(key: \"NOT\", login: \"bob\", input: $input) }";
        for person in ["bob", "ivo"] {
            on.state().store().ensure_user(person, "", "").unwrap();
        }
        on.data(join, json!({ "input": { "role": "read" } })).await;
        Issues { on }
    }

    async fn as_person(&self, person: &str, request: TestRequest) -> Reply {
        let request = request
            .insert_header(("host", "box.local"))
            .insert_header(("authorization", format!("token {}", admin_token())))
            .insert_header(("x-losos-as", person));
        self.on.send(request).await
    }

    async fn send(&self, person: &str, name: &str, bytes: &'static str) -> Reply {
        let address = format!("/api/v1/tracker/projects/NOT/files?name={name}");
        let request = TestRequest::post().uri(&address).set_payload(bytes);
        self.as_person(person, request).await
    }

    async fn fetch(&self, person: &str, file: &Value) -> Reply {
        let uuid = file["uuid"].as_str().unwrap();
        let address = format!("/api/v1/tracker/files/{uuid}/file");
        self.as_person(person, TestRequest::get().uri(&address))
            .await
    }
}

fn said(reply: &Reply, name: header::HeaderName) -> &str {
    reply
        .headers()
        .get(name)
        .map_or("", |v| v.to_str().unwrap())
}

#[actix_web::test]
async fn a_reader_sends_a_file_and_only_the_projects_people_fetch_it() {
    let tmp = tempfile::tempdir().unwrap();
    let issues = Issues::at(tmp.path()).await;
    let sent = issues.send("bob", "v%C3%BDkres.json", "{\"a\":1}").await;
    assert_eq!(sent.status(), StatusCode::CREATED, "{sent:?}");
    assert_eq!(sent.body()["name"], "výkres.json");
    assert_eq!(sent.body()["size"], 7);

    let back = issues.fetch("eva", sent.body()).await;
    assert_eq!(back.status(), StatusCode::OK);
    assert_eq!(*back.body(), json!({ "a": 1 }));
    assert_eq!(
        said(&back, header::CONTENT_TYPE),
        "application/octet-stream"
    );
    assert!(said(&back, header::CONTENT_DISPOSITION).starts_with("attachment;"));
    assert_eq!(said(&back, header::X_CONTENT_TYPE_OPTIONS), "nosniff");

    let hidden = issues.fetch("ivo", sent.body()).await;
    assert_eq!(hidden.status(), StatusCode::NOT_FOUND);
    let refused = issues.send("ivo", "a.txt", "a").await;
    assert_eq!(refused.status(), StatusCode::NOT_FOUND);
}

#[actix_web::test]
async fn pictures_and_recordings_are_shown_and_nothing_else_is() {
    let tmp = tempfile::tempdir().unwrap();
    let issues = Issues::at(tmp.path()).await;
    for (name, kind) in [("a.png", "image/png"), ("voice.ogg", "audio/ogg")] {
        let sent = issues.send("eva", name, "bytes").await;
        let back = issues.fetch("eva", sent.body()).await;
        assert_eq!(said(&back, header::CONTENT_TYPE), kind);
        assert_eq!(said(&back, header::CONTENT_DISPOSITION), "");
    }
    let page = issues.send("eva", "a.svg", "<svg/>").await;
    let back = issues.fetch("eva", page.body()).await;
    assert_eq!(
        said(&back, header::CONTENT_TYPE),
        "application/octet-stream"
    );
}

#[actix_web::test]
async fn an_empty_or_nameless_file_and_a_visitor_are_refused() {
    let tmp = tempfile::tempdir().unwrap();
    let issues = Issues::at(tmp.path()).await;
    for (name, bytes) in [("a.txt", ""), ("..", "a")] {
        let refused = issues.send("eva", name, bytes).await;
        assert_eq!(refused.status(), StatusCode::UNPROCESSABLE_ENTITY, "{name}");
    }
    let left = std::fs::read_dir(tmp.path().join("issue-files")).unwrap();
    assert_eq!(left.count(), 0, "a refused file stayed on the disk");
    let visitor = TestRequest::post()
        .uri("/api/v1/tracker/projects/NOT/files?name=a.txt")
        .insert_header(("host", "box.local"))
        .set_payload("a");
    let refused = issues.on.send(visitor).await;
    assert_eq!(refused.status(), StatusCode::UNAUTHORIZED);
}
