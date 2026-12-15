use super::*;

#[actix_web::test]
pub(super) async fn comments_open_a_topic_once_and_keep_their_author() {
    let r = rig();
    let app = app!(r);
    let comment = |who: &str, author: Option<&str>| {
        as_person(test::TestRequest::post().uri("/api/forum/comments"), who)
            .set_json(json!({
                "ref": "blog:ana/hello",
                "title": "Hello",
                "url": "/blog/ana/hello",
                "body": format!("from {who}"),
                "author": author,
            }))
            .to_request()
    };
    let res = test::call_service(&app, comment("ben", None)).await;
    assert_eq!(res.status(), StatusCode::OK);
    let res = test::call_service(&app, comment("cyril", Some("cyril"))).await;
    assert_eq!(res.status(), StatusCode::OK);
    let res = test::call_service(&app, comment("cyril", Some("ben"))).await;
    assert_eq!(res.status(), StatusCode::FORBIDDEN);

    let res = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/api/forum/comments?ref=blog:ana/hello")
            .to_request(),
    )
    .await;
    let v: Value = test::read_body_json(res).await;
    assert_eq!(
        v["topic"]["category"],
        store::Builtin::BlogComments.slug(),
        "{v}"
    );
    let posts = v["posts"].as_array().unwrap();
    assert_eq!(posts.len(), 2);
    assert_eq!(posts[0]["author"], "ben");
    assert_eq!(posts[1]["author"], "cyril");
}

#[actix_web::test]
pub(super) async fn a_blog_post_is_published_and_found_on_the_fediverse() {
    let r = rig();
    let app = app!(r);
    let res = test::call_service(
        &app,
        as_person(test::TestRequest::post().uri("/blog/ana/new"), "ana")
            .set_form([
                ("title", "Hello, world"),
                ("summary", ""),
                ("slug", ""),
                ("body", "# Hi\n\nFirst post."),
            ])
            .to_request(),
    )
    .await;
    assert_eq!(res.status(), StatusCode::SEE_OTHER);
    assert!(
        location(&res).starts_with("/blog/ana/hello-world"),
        "{}",
        location(&res)
    );

    // Someone else cannot write on ana's blog.
    let res = test::call_service(
        &app,
        as_person(test::TestRequest::post().uri("/blog/ana/new"), "ben")
            .set_form([("title", "Not mine"), ("body", "x")])
            .to_request(),
    )
    .await;
    assert_ne!(res.status(), StatusCode::SEE_OTHER);
    assert_eq!(r.forum.store.articles("ana", 0).unwrap().len(), 1);

    let res = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/blog/ana/hello-world")
            .to_request(),
    )
    .await;
    assert_eq!(res.status(), StatusCode::OK);
    assert!(body_text(res).await.contains("First post."));

    let res = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/.well-known/webfinger?resource=acct:ana@box.edge.example")
            .to_request(),
    )
    .await;
    assert_eq!(res.status(), StatusCode::OK);
    let v: Value = test::read_body_json(res).await;
    assert_eq!(v["subject"], "acct:ana@box.edge.example");

    let res = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/blog/ana")
            .insert_header(("accept", ap::Vocabulary::ActivityJson.text()))
            .to_request(),
    )
    .await;
    assert_eq!(res.status(), StatusCode::OK);
    let v: Value = test::read_body_json(res).await;
    assert_eq!(v["id"], "https://box.edge.example/blog/ana");
    assert!(v["publicKey"]["publicKeyPem"]
        .as_str()
        .unwrap()
        .contains("PUBLIC KEY"));

    // Nobody is known as "zed", so there is no blog to find.
    let res = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/.well-known/webfinger?resource=acct:zed@box.edge.example")
            .to_request(),
    )
    .await;
    assert_eq!(res.status(), StatusCode::NOT_FOUND);

    // A closed gate stops federation: no WebFinger, no inbox.
    r.open.store(false, Ordering::SeqCst);
    let res = test::call_service(
        &app,
        test::TestRequest::get()
            .uri("/.well-known/webfinger?resource=acct:ana@box.edge.example")
            .to_request(),
    )
    .await;
    assert_eq!(res.status(), StatusCode::NOT_FOUND);
}
