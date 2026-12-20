use super::*;

#[actix_web::test]
pub(super) async fn a_visitor_reads_and_is_asked_to_sign_in_to_write() {
    let r = rig();
    let app = app!(r);
    let res = test::call_service(&app, test::TestRequest::get().uri("/forum/").to_request()).await;
    assert_eq!(res.status(), StatusCode::OK);
    let html = body_text(res).await;
    assert!(html.contains("data-forum=\"index\""), "{html}");
    assert!(html.contains("data-forum-sign-in"));

    let res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/forum/c/general/topics")
            .set_form([("title", "Hi"), ("body", "There")])
            .to_request(),
    )
    .await;
    assert_eq!(res.status(), StatusCode::SEE_OTHER);
    assert!(location(&res).starts_with("/auth/?rd="));
}

#[actix_web::test]
pub(super) async fn a_person_starts_a_topic_and_replies() {
    let r = rig();
    let app = app!(r);
    let res = test::call_service(
        &app,
        as_person(
            test::TestRequest::post().uri("/forum/c/general/topics"),
            "ana",
        )
        .set_form([
            ("title", "Printer on the LAN"),
            ("body", "Does **anyone** share one?"),
        ])
        .to_request(),
    )
    .await;
    assert_eq!(res.status(), StatusCode::SEE_OTHER);
    let to = location(&res);
    assert!(to.starts_with("/forum/t/"), "{to}");
    let id: i64 = to["/forum/t/".len()..]
        .split(['?', '#'])
        .next()
        .unwrap()
        .parse()
        .unwrap();

    let res = test::call_service(
        &app,
        as_person(
            test::TestRequest::post().uri(&format!("/forum/t/{id}/replies")),
            "ben",
        )
        .set_form([("body", "Mine is at the office.")])
        .to_request(),
    )
    .await;
    assert_eq!(res.status(), StatusCode::SEE_OTHER);

    let res = test::call_service(
        &app,
        test::TestRequest::get()
            .uri(&format!("/forum/t/{id}"))
            .to_request(),
    )
    .await;
    assert_eq!(res.status(), StatusCode::OK);
    let html = body_text(res).await;
    assert!(html.contains("Printer on the LAN"));
    assert!(html.contains("<strong>anyone</strong>"));
    assert!(html.contains("Mine is at the office."));

    let res = test::call_service(
        &app,
        test::TestRequest::get().uri("/forum/latest").to_request(),
    )
    .await;
    assert!(body_text(res).await.contains("Printer on the LAN"));
}

#[actix_web::test]
pub(super) async fn a_form_from_another_site_is_refused() {
    let r = rig();
    let app = app!(r);
    let res = test::call_service(
        &app,
        as_person(
            test::TestRequest::post().uri("/forum/c/general/topics"),
            "ana",
        )
        .insert_header(("sec-fetch-site", "cross-site"))
        .set_form([("title", "x"), ("body", "y")])
        .to_request(),
    )
    .await;
    assert_eq!(res.status(), StatusCode::FORBIDDEN);
    let res = test::call_service(
        &app,
        as_person(
            test::TestRequest::post().uri("/forum/c/general/topics"),
            "ana",
        )
        .insert_header(("origin", "https://evil.example"))
        .set_form([("title", "x"), ("body", "y")])
        .to_request(),
    )
    .await;
    assert_eq!(res.status(), StatusCode::FORBIDDEN);
    assert_eq!(
        r.forum.store.latest(0).unwrap(),
        [] as [crate::forum::store::Topic; 0]
    );
}

#[actix_web::test]
pub(super) async fn a_closed_gate_leaves_the_forum_readable_only() {
    let r = rig();
    r.open.store(false, Ordering::SeqCst);
    let app = app!(r);
    let res = test::call_service(
        &app,
        as_person(test::TestRequest::get().uri("/forum/"), "ana").to_request(),
    )
    .await;
    assert_eq!(res.status(), StatusCode::OK);
    assert!(body_text(res).await.contains("data-forum-closed"));

    let res = test::call_service(
        &app,
        as_person(test::TestRequest::post().uri("/api/forum/topics"), "ana")
            .set_json(json!({ "category": "general", "title": "x", "body": "y" }))
            .to_request(),
    )
    .await;
    assert_eq!(res.status(), StatusCode::CONFLICT);
    let v: Value = test::read_body_json(res).await;
    assert_eq!(v["reason"], "secondaryPath");

    let res = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/forum/status")
            .to_request(),
    )
    .await;
    let v: Value = test::read_body_json(res).await;
    assert_eq!(v["open"], false);
    assert_eq!(v["federating"], false);
}

#[actix_web::test]
pub(super) async fn a_channel_hands_out_only_newer_messages() {
    let r = rig();
    let app = app!(r);
    for body in ["one", "two", "three"] {
        let res = test::call_service(
            &app,
            as_person(
                test::TestRequest::post().uri("/forum/c/lounge/messages"),
                "ana",
            )
            .set_form([("body", body)])
            .to_request(),
        )
        .await;
        assert_eq!(res.status(), StatusCode::SEE_OTHER);
    }
    let all = r.forum.store.messages("lounge", None, 100).unwrap();
    assert_eq!(all.len(), 3);
    let res = test::call_service(
        &app,
        test::TestRequest::get()
            .uri(&format!("/forum/c/lounge/messages?after={}", all[0].id))
            .to_request(),
    )
    .await;
    let html = body_text(res).await;
    assert!(!html.contains(">one<"), "{html}");
    assert!(html.contains("two") && html.contains("three"));
    assert_eq!(html.matches("data-message=").count(), 2);

    let res = test::call_service(
        &app,
        test::TestRequest::get().uri("/forum/c/lounge").to_request(),
    )
    .await;
    let html = body_text(res).await;
    assert!(html.contains("data-forum-messages=\"/forum/c/lounge\""));
    assert!(html.contains("/forum/live.js"));
    let res = test::call_service(
        &app,
        test::TestRequest::get().uri("/forum/live.js").to_request(),
    )
    .await;
    assert_eq!(res.status(), StatusCode::OK);
}
