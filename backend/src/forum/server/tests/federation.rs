use super::*;
use losos_forum_core::reference::Reference;

/// A follower on another server, with its own key.
pub(super) fn remote(net: &FakeNet) -> (String, String) {
    let (public, private) = ap::Keys::make(&mut rand::rng()).unwrap();
    let id = "https://social.example/users/zoe".to_string();
    net.docs.lock().unwrap().insert(
        id.clone(),
        json!({
            "id": id,
            "type": "Person",
            "preferredUsername": "zoe",
            "inbox": "https://social.example/users/zoe/inbox",
            "endpoints": { "sharedInbox": "https://social.example/inbox" },
            "publicKey": { "id": format!("{id}#main-key"), "owner": id, "publicKeyPem": public },
        }),
    );
    (id, private)
}

pub(super) fn signed(private: &str, key_id: &str, path: &str, body: &Value) -> test::TestRequest {
    let bytes = body.to_string().into_bytes();
    let url = format!("https://box.edge.example{path}");
    let (at, mut rng) = (store::Text::now(), rand::rng());
    let headers = ap::Signatures::sign_post(private, key_id, &url, &bytes, at, &mut rng).unwrap();
    let mut req = test::TestRequest::post().uri(path).set_payload(bytes);
    for (k, v) in headers {
        req = req.insert_header((k, v));
    }
    req.insert_header(("content-type", ap::Vocabulary::ActivityJson.text()))
}

#[actix_web::test]
pub(super) async fn a_signed_follow_is_accepted_and_posts_reach_the_follower() {
    let r = rig();
    let app = app!(r);
    r.forum.store.saw("ana", "Ana").unwrap();
    let (zoe, private) = remote(&r.net);
    let follow = json!({
        "@context": "https://www.w3.org/ns/activitystreams",
        "id": "https://social.example/f/1",
        "type": "Follow",
        "actor": zoe,
        "object": "https://box.edge.example/blog/ana",
    });

    // Unsigned: refused.
    let res = test::call_service(
        &app,
        test::TestRequest::post()
            .uri("/blog/ana/inbox")
            .set_json(&follow)
            .to_request(),
    )
    .await;
    assert_eq!(res.status(), StatusCode::UNAUTHORIZED);

    // Signed by a key that is not the actor's: refused.
    let (_, stranger) = ap::Keys::make(&mut rand::rng()).unwrap();
    let res = test::call_service(
        &app,
        signed(
            &stranger,
            &format!("{zoe}#main-key"),
            "/blog/ana/inbox",
            &follow,
        )
        .to_request(),
    )
    .await;
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
    assert_eq!(
        r.forum.store.followers("ana").unwrap(),
        [] as [store::Follower; 0]
    );

    let res = test::call_service(
        &app,
        signed(
            &private,
            &format!("{zoe}#main-key"),
            "/blog/ana/inbox",
            &follow,
        )
        .to_request(),
    )
    .await;
    assert_eq!(res.status(), StatusCode::ACCEPTED);
    let followers = r.forum.store.followers("ana").unwrap();
    assert_eq!(followers.len(), 1);
    assert_eq!(*followers[0].inbox(), "https://social.example/inbox");

    // A post goes out to the follower, signed by ana's key.
    let res = test::call_service(
        &app,
        as_person(test::TestRequest::post().uri("/blog/ana/new"), "ana")
            .set_form([("title", "Out"), ("body", "To the fediverse")])
            .to_request(),
    )
    .await;
    assert_eq!(res.status(), StatusCode::SEE_OTHER);
    let sent = Deliverer::deliver(&r.forum).unwrap();
    assert!(sent >= 2, "the Accept and the Create: {sent}");
    let posted = r.net.posted.lock().unwrap().clone();
    let kinds: Vec<String> = posted
        .iter()
        .map(|(_, _, b)| {
            serde_json::from_slice::<Value>(b).unwrap()["type"]
                .as_str()
                .unwrap()
                .to_string()
        })
        .collect();
    assert!(kinds.contains(&"Accept".to_string()), "{kinds:?}");
    assert!(kinds.contains(&"Create".to_string()), "{kinds:?}");
    let (url, headers, body) = posted
        .iter()
        .find(|(_, _, b)| String::from_utf8_lossy(b).contains("Create"))
        .unwrap();
    assert_eq!(url, "https://social.example/inbox");
    let sig = headers.iter().find(|(k, _)| k == "signature").unwrap();
    let sig = ap::Signatures::parse_signature(&sig.1).unwrap();
    assert_eq!(*sig.key_id(), "https://box.edge.example/blog/ana#main-key");
    let (public, _) = r
        .forum
        .store
        .keys("ana", || ap::Keys::make(&mut rand::rng()))
        .unwrap();
    let hs: Vec<(&str, String)> = headers
        .iter()
        .map(|(k, v)| (k.as_str(), v.clone()))
        .collect();
    ap::Signatures::verify(&sig, &public, "/inbox", &hs, body, store::Text::now()).unwrap();
    assert!(store_is_empty(&r.forum));

    // A reply from the follower lands under the post, and its Delete takes
    // it away again.
    let article = r.forum.store.articles("ana", 0).unwrap().remove(0);
    let note = "https://social.example/n/7";
    let reply = json!({
        "id": "https://social.example/a/7",
        "type": "Create",
        "actor": zoe,
        "object": {
            "id": note,
            "type": "Note",
            "attributedTo": zoe,
            "inReplyTo": format!("https://box.edge.example/blog/ana/{}", article.slug()),
            "content": "<p>Nice <script>x</script>post</p>",
        },
    });
    let res = test::call_service(
        &app,
        signed(
            &private,
            &format!("{zoe}#main-key"),
            "/blog/ana/inbox",
            &reply,
        )
        .to_request(),
    )
    .await;
    assert_eq!(res.status(), StatusCode::ACCEPTED);
    let reference = Reference::article("ana", article.slug());
    let topic = r.forum.store.topic_by_ref(&reference).unwrap().unwrap();
    let posts = r.forum.store.posts(topic.id(), 0).unwrap();
    assert_eq!(posts.len(), 1);
    assert!(!posts[0].html().contains("<script"), "{}", posts[0].html());

    let delete = json!({
        "id": "https://social.example/d/7",
        "type": "Delete",
        "actor": zoe,
        "object": { "id": note, "type": "Tombstone" },
    });
    let res = test::call_service(
        &app,
        signed(
            &private,
            &format!("{zoe}#main-key"),
            "/blog/ana/inbox",
            &delete,
        )
        .to_request(),
    )
    .await;
    assert_eq!(res.status(), StatusCode::ACCEPTED);
    assert!(r.forum.store.topic_by_ref(&reference).unwrap().is_none());
}

pub(super) fn store_is_empty(f: &Forum) -> bool {
    f.store.due(100).unwrap().is_empty()
}
