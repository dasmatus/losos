//! Who gets in, and what answers from outside.

use super::desk::Desk;
use actix_web::test::TestRequest;
use serde_json::{json, Value};

#[actix_web::test]
async fn the_routes_behind_the_fields_are_shut_from_outside() {
    let desk = Desk::new();
    desk.put("a.txt", "text").await;
    for shut in [
        "/cloud/api/me",
        "/cloud/api/files?path=",
        "/cloud/api//me",
        "/cloud/api/office/extensions",
        "/cloud/api/calendar/calendars",
        "/%63loud/api/office/extensions",
        "/kb/api/",
        "/kb/api/family/site",
    ] {
        let (status, body) = desk.send(Some("eva"), TestRequest::get().uri(shut)).await;
        assert_eq!(status, 404, "{shut}: {body}");
    }
    let kept = TestRequest::get().uri("/cloud/api/files/content?path=a.txt");
    assert_eq!(desk.send(Some("eva"), kept).await, (200, "text".into()));
    let phone = TestRequest::get().uri("/status.php");
    assert_eq!(desk.send(None, phone).await.0, 200);
}

#[actix_web::test]
async fn nobody_is_told_to_sign_in_before_anything_is_read() {
    let desk = Desk::new();
    let request = || TestRequest::post().uri("/cloud/api/graphql");
    let (status, body) = desk
        .send(None, request().set_payload("not even json"))
        .await;
    assert_eq!(status, 401);
    let body: Value = serde_json::from_str(&body).unwrap();
    assert_eq!(body["code"], "signIn");
    // Naming the reader is nginx's alone; a wrong password is nobody too,
    // and is not tried once for each field.
    let wrong = ("authorization", "Basic ZXZhOndyb25n");
    for endpoint in ["/cloud/api/graphql", "/kb/api/graphql"] {
        let request = TestRequest::post().uri(endpoint).insert_header(wrong);
        let request = request.set_json(json!({ "query": "{ __typename }" }));
        assert_eq!(desk.send(None, request).await.0, 401, "{endpoint}");
    }
}

#[actix_web::test]
async fn another_site_cannot_ask_with_the_persons_cookie() {
    let desk = Desk::new();
    let query = json!({ "query": "{ me { login } }" });
    let post = || TestRequest::post().uri("/cloud/api/graphql");
    let foreign = || post().insert_header(("origin", "https://elsewhere.example"));
    let change = json!({ "query": "mutation { trashEmpty { deleted } }" });
    let (status, _) = desk.send(Some("eva"), foreign().set_json(&change)).await;
    assert_eq!(status, 403);
    // A box behind a forwarded port sees a Host without it, so its own pages
    // look like another site. They may read, and no other site sees the answer.
    let (status, _) = desk.send(Some("eva"), foreign().set_json(&query)).await;
    assert_eq!(status, 200);
    let form = post().insert_header(("content-type", "text/plain"));
    let (status, _) = desk
        .send(Some("eva"), form.set_payload(query.to_string()))
        .await;
    assert_eq!(status, 415);
    let read = TestRequest::get().uri("/cloud/api/graphql?query=%7Bme%7Blogin%7D%7D");
    let (status, body) = desk.send(Some("eva"), read).await;
    assert_eq!(
        (status, body.as_str()),
        (200, r#"{"data":{"me":{"login":"eva"}}}"#)
    );
    let write = "/cloud/api/graphql?query=mutation%7BtrashEmpty%7Bdeleted%7D%7D";
    let (status, _) = desk.send(Some("eva"), TestRequest::get().uri(write)).await;
    assert_eq!(status, 405);
}

#[actix_web::test]
async fn a_reader_nobody_signed_in_asks_for_little_at_once() {
    let desk = Desk::new();
    let many: Vec<_> = (0..8)
        .map(|at| format!("f{at}: sites {{ sites {{ slug }} }}"))
        .collect();
    let many = many.join(" ");
    let query = json!({ "query": format!("{{ {many} }}") });
    let ask = || TestRequest::post().uri("/kb/api/graphql").set_json(&query);
    let (_, signed_out) = desk.send(None, ask()).await;
    assert!(signed_out.contains(r#""code":"tooMany""#), "{signed_out}");
    let (_, signed_in) = desk.send(Some("eva"), ask()).await;
    assert!(!signed_in.contains("errors"), "{signed_in}");
    let schema = json!({ "query": "{ __schema { types { name } } }" });
    let ask = || TestRequest::post().uri("/kb/api/graphql").set_json(&schema);
    let (_, signed_out) = desk.send(None, ask()).await;
    assert!(signed_out.contains("asks for too much"), "{signed_out}");
    let (_, signed_in) = desk.send(Some("eva"), ask()).await;
    assert!(!signed_in.contains("errors"), "{signed_in}");
}

#[actix_web::test]
async fn a_request_that_is_too_large_is_told_so() {
    let desk = Desk::new();
    let long = json!({ "query": "{ __typename }", "variables": { "a": "x".repeat(65 << 10) } });
    let request = TestRequest::post().uri("/kb/api/graphql").set_json(&long);
    let (status, body) = desk.send(None, request).await;
    assert_eq!(status, 413);
    assert!(body.contains(r#""code":"tooLarge""#), "{body}");
}

#[actix_web::test]
async fn the_account_and_its_devices() {
    let desk = Desk::new();
    let me = desk.ask("me", json!({})).await;
    assert_eq!(
        (&me["login"], &me["name"]),
        (&json!("eva"), &json!("Eva Kováčová"))
    );
    let made = desk
        .ask(
            "appPasswordCreate",
            json!({ "input": { "client": "A phone" } }),
        )
        .await;
    assert!(made.to_string().len() > 20, "{made}");
    let devices = desk.ask("devices", json!({})).await;
    let device = &devices["devices"][0];
    assert_eq!(
        desk.ask("deviceRevoke", json!({ "id": device["id"] }))
            .await,
        true
    );
    let again = desk
        .refused("deviceRevoke", json!({ "id": device["id"] }))
        .await;
    assert_eq!(again, (404, "notFound".into()));

    let start = TestRequest::post().uri("/index.php/login/v2");
    let (_, started) = desk.send(None, start).await;
    let started: Value = serde_json::from_str(&started).unwrap();
    let token = started["login"]
        .as_str()
        .unwrap()
        .rsplit('/')
        .next()
        .unwrap();
    let token = token.rsplit('=').next().unwrap();
    let waiting = desk.ask("connection", json!({ "token": token })).await;
    assert_eq!(waiting["granted"], false);
    desk.ask("connectionGrant", json!({ "token": token })).await;
}
