//! The HTTP side end to end, on an in-memory store, a gate the test sets
//! and a network that answers from a map.

use super::*;
use actix_web::{test, App};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

/// One POST: where, its headers, its body.
type Posted = (String, Vec<(String, String)>, Vec<u8>);

/// A network of documents, recording what was posted.
#[derive(Default)]
struct FakeNet {
    docs: Mutex<HashMap<String, Value>>,
    posted: Mutex<Vec<Posted>>,
}

impl Net for Arc<FakeNet> {
    fn fetch(&self, url: &str) -> store::Result<Value> {
        let url = url.split('#').next().unwrap_or(url);
        self.docs
            .lock()
            .unwrap()
            .get(url)
            .cloned()
            .ok_or(Error::NotFound)
    }
    fn post(&self, url: &str, headers: &[(String, String)], body: &[u8]) -> store::Result<()> {
        self.posted
            .lock()
            .unwrap()
            .push((url.to_string(), headers.to_vec(), body.to_vec()));
        Ok(())
    }
}

struct Rig {
    forum: web::Data<Forum>,
    open: Arc<AtomicBool>,
    net: Arc<FakeNet>,
}

fn rig() -> Rig {
    let open = Arc::new(AtomicBool::new(true));
    let net = Arc::new(FakeNet::default());
    let g = Arc::clone(&open);
    let forum = Forum {
        store: Store::memory().unwrap(),
        ui_dir: None,
        gate: Box::new(move || {
            if g.load(Ordering::SeqCst) {
                Gate::open()
            } else {
                Gate::closed("secondaryPath")
            }
        }),
        tunnel_name: Some("box.edge.example".into()),
        public_names: None,
        net: Box::new(Arc::clone(&net)),
        lososd: None,
        office: false,
    };
    Rig {
        forum: web::Data::new(forum),
        open,
        net,
    }
}

macro_rules! app {
    ($rig:expr) => {
        test::init_service(App::new().app_data($rig.forum.clone()).configure(routes)).await
    };
}

fn as_person(req: test::TestRequest, name: &str) -> test::TestRequest {
    req.insert_header((USER, name))
        .insert_header((NAME, "Ana Nová"))
        .insert_header((GROUPS, "losos-people"))
        .insert_header(("host", "box.local"))
}

fn location(res: &actix_web::dev::ServiceResponse) -> String {
    res.headers()
        .get(header::LOCATION)
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default()
        .to_string()
}

async fn body_text(res: actix_web::dev::ServiceResponse) -> String {
    String::from_utf8(test::read_body(res).await.to_vec()).unwrap()
}

#[actix_web::test]
async fn a_visitor_reads_and_is_asked_to_sign_in_to_write() {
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
async fn a_person_starts_a_topic_and_replies() {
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
async fn a_form_from_another_site_is_refused() {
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
    assert!(r.forum.store.latest(0).unwrap().is_empty());
}

#[actix_web::test]
async fn a_closed_gate_leaves_the_forum_readable_only() {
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
async fn a_channel_hands_out_only_newer_messages() {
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

#[actix_web::test]
async fn comments_open_a_topic_once_and_keep_their_author() {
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
    assert_eq!(v["topic"]["category"], store::BLOG_COMMENTS, "{v}");
    let posts = v["posts"].as_array().unwrap();
    assert_eq!(posts.len(), 2);
    assert_eq!(posts[0]["author"], "ben");
    assert_eq!(posts[1]["author"], "cyril");
}

#[actix_web::test]
async fn a_blog_post_is_published_and_found_on_the_fediverse() {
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
            .insert_header(("accept", ap::ACTIVITY_JSON))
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

/// A follower on another server, with its own key.
fn remote(net: &FakeNet) -> (String, String) {
    let (public, private) = ap::make_keys().unwrap();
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

fn signed(private: &str, key_id: &str, path: &str, body: &Value) -> test::TestRequest {
    let bytes = body.to_string().into_bytes();
    let url = format!("https://box.edge.example{path}");
    let headers = ap::sign_post(private, key_id, &url, &bytes, store::now()).unwrap();
    let mut req = test::TestRequest::post().uri(path).set_payload(bytes);
    for (k, v) in headers {
        req = req.insert_header((k, v));
    }
    req.insert_header(("content-type", ap::ACTIVITY_JSON))
}

#[actix_web::test]
async fn a_signed_follow_is_accepted_and_posts_reach_the_follower() {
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
    let (_, stranger) = ap::make_keys().unwrap();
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
    assert!(r.forum.store.followers("ana").unwrap().is_empty());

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
    assert_eq!(followers[0].inbox, "https://social.example/inbox");

    // A post goes out to the follower, signed by ana's key.
    let res = test::call_service(
        &app,
        as_person(test::TestRequest::post().uri("/blog/ana/new"), "ana")
            .set_form([("title", "Out"), ("body", "To the fediverse")])
            .to_request(),
    )
    .await;
    assert_eq!(res.status(), StatusCode::SEE_OTHER);
    let sent = deliver(&r.forum).unwrap();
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
    let sig = ap::parse_signature(&sig.1).unwrap();
    assert_eq!(sig.key_id, "https://box.edge.example/blog/ana#main-key");
    let (public, _) = r.forum.store.keys("ana", ap::make_keys).unwrap();
    let hs: Vec<(&str, String)> = headers
        .iter()
        .map(|(k, v)| (k.as_str(), v.clone()))
        .collect();
    ap::verify(&sig, &public, "/inbox", &hs, body, store::now()).unwrap();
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
            "inReplyTo": format!("https://box.edge.example/blog/ana/{}", article.slug),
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
    let reference = comment_ref("ana", &article.slug);
    let topic = r.forum.store.topic_by_ref(&reference).unwrap().unwrap();
    let posts = r.forum.store.posts(topic.id, 0).unwrap();
    assert_eq!(posts.len(), 1);
    assert!(!posts[0].html.contains("<script"), "{}", posts[0].html);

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

fn store_is_empty(f: &Forum) -> bool {
    f.store.due(100).unwrap().is_empty()
}
