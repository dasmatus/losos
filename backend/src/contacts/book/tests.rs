use super::*;
use crate::cloud::contacts::{Ranked, Suggestion};
use crate::cloud::{server, Cloud, Config};
use crate::fake::FakeLosos;
use actix_web::test::{call_service, init_service, read_body, TestRequest};
use actix_web::App;
use serde_json::json;
use std::sync::Arc;

#[test]
fn the_book_is_asked_as_the_person_and_a_silent_cloud_is_an_empty_book() {
    let eva = Suggestion::build()
        .key("contact:7".into())
        .source("contact".into())
        .name("Eva Nováková".into())
        .picture(None)
        .emails(vec![])
        .matrix_id(None)
        .mesh_address(None)
        .contact_id(Some("7".into()))
        .account(None)
        .box_name(None)
        .done();
    let book = Matches::new(vec![Ranked::new(0, eva)], vec![]);
    let mut fake = FakeLosos::default();
    let answer = json!({ "data": { "contactMatches": book } }).to_string();
    fake.cloud_answers_mut()
        .push_back((200, answer.into_bytes()));
    let got = Book::matches(&mut fake, "notshared", "eva nov", Want::Email);
    assert_eq!(got, book);
    assert_eq!(*fake.cloud_calls(), ["contacts notshared email eva nov"]);
    let silent = Book::matches(&mut fake, "notshared", "x", Want::Any);
    assert_eq!(silent, Matches::default());
    // "On this box" needs no book.
    let on_this_box = Book::matches(&mut fake, "notshared", "", Want::Box);
    assert_eq!(on_this_box, Matches::default());
    assert_eq!(fake.cloud_calls().len(), 2);
}

#[test]
fn a_refused_field_is_an_empty_book() {
    let refused = json!({
        "data": null,
        "errors": [{ "message": "no such call", "extensions": { "status": 404 } }],
    });
    for body in [refused.to_string(), "<html>".into()] {
        assert_eq!(Book::read(body.as_bytes()), Matches::default(), "{body}");
    }
}

/// The request's own bytes, answered by LosOS Cloud itself.
#[actix_web::test]
async fn the_cloud_answers_the_request_lososd_writes() {
    let folder = tempfile::tempdir().unwrap();
    let cloud = Arc::new(Cloud::open(folder.path(), Config::default()).unwrap());
    let app = init_service(App::new().configure(server::configure(cloud, true))).await;
    let post = |body: String| {
        TestRequest::post()
            .uri("/cloud/api/graphql")
            .insert_header(("x-losos-cloud-user", "eva"))
            .insert_header(("content-type", "application/json; charset=utf-8"))
            .set_payload(body)
            .to_request()
    };
    let contact = json!({ "name": "Jana \"J\" Kováčová", "matrix": "@jana:box.local",
        "emails": [{ "value": "jana@example.org" }] });
    let create = "mutation ($input: ContactInput!) { contactCreate(input: $input) { id } }";
    let create = json!({ "query": create, "variables": { "input": contact } });
    let made = read_body(call_service(&app, post(create.to_string())).await).await;
    assert!(
        !String::from_utf8_lossy(&made).contains("errors"),
        "{made:?}"
    );

    let bytes = CloudRequest::ContactMatches {
        user: "eva",
        query: "jana \"j",
        want: "any",
    }
    .bytes();
    let text = String::from_utf8(bytes).unwrap();
    let (head, body) = text.split_once("\r\n\r\n").unwrap();
    assert!(
        head.starts_with("POST /cloud/api/graphql HTTP/1.1\r\n"),
        "{head}"
    );
    assert!(head.contains("X-Losos-Cloud-User: eva\r\n"), "{head}");
    let kind = "Content-Type: application/json; charset=utf-8\r\n";
    assert!(head.contains(kind), "{head}");
    let length = format!("Content-Length: {}\r\n", body.len());
    assert!(head.contains(&length), "{head}");

    let answer = call_service(&app, post(body.to_string())).await;
    assert_eq!(answer.status(), 200);
    let found = Book::read(&read_body(answer).await);
    assert_eq!(*found.known_matrix_ids(), ["@jana:box.local"]);
    let [jana] = found.matches().as_slice() else {
        panic!("{found:?}");
    };
    assert_eq!(*jana.suggestion().name(), "Jana \"J\" Kováčová");
    assert_eq!(*jana.suggestion().emails(), ["jana@example.org"]);
    assert!(jana.suggestion().contact_id().is_some());
}
