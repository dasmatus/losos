use super::*;

#[actix_web::test]
pub(super) async fn a_document_lands_on_its_writers_own_blog() {
    let r = rig();
    let app = app!(r);
    let publish = |who: &str, body: Value| {
        as_person(test::TestRequest::post().uri("/api/forum/articles"), who)
            .set_json(body)
            .to_request()
    };
    let doc = json!({
        "title": "Trip plan",
        "summary": "Where we go",
        "body": "# Trip plan\n\n<Callout type=\"note\">Bring water.</Callout>\n",
    });
    let res = test::call_service(&app, publish("ana", doc)).await;
    assert_eq!(res.status(), StatusCode::OK);
    let v: Value = test::read_body_json(res).await;
    assert_eq!(v["url"], "/blog/ana/trip-plan", "{v}");
    assert_eq!(v["article"]["title"], "Trip plan");

    let res = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/blog/ana/trip-plan")
            .to_request(),
    )
    .await;
    assert_eq!(res.status(), StatusCode::OK);
    assert!(body_text(res).await.contains("Bring water."));

    let res = test::call_service(&app, publish("ana", json!({ "title": " ", "body": "x" }))).await;
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
}

#[actix_web::test]
pub(super) async fn publishing_needs_a_person_and_an_open_gate() {
    let r = rig();
    let app = app!(r);
    let body = json!({ "title": "x", "body": "y" });
    let res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/api/forum/articles")
            .set_json(body.clone())
            .to_request(),
    )
    .await;
    assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
    r.open.store(false, Ordering::SeqCst);
    let res = test::call_service(
        &app,
        as_person(test::TestRequest::post().uri("/api/forum/articles"), "ana")
            .set_json(body)
            .to_request(),
    )
    .await;
    assert_eq!(res.status(), StatusCode::CONFLICT);
}
