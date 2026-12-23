use super::*;

/// The items `asker` gets for `name`, or the status when there are none.
async fn written(r: &Rig, asker: Option<&str>, name: &str) -> (StatusCode, Vec<Value>) {
    let app = app!(r);
    let get = test::TestRequest::get().uri(&format!("/api/forum/people/{name}"));
    let get = match asker {
        Some(who) => as_person(get, who),
        None => get,
    };
    let res = test::call_service(&app, get.to_request()).await;
    let status = res.status();
    let body: Value = test::read_body_json(res).await;
    let items = body["items"].as_array().cloned().unwrap_or_default();
    (status, items)
}

#[actix_web::test]
pub(super) async fn a_persons_card_lists_what_they_wrote() {
    let r = rig();
    let store = &r.forum.store;
    let eva = Person {
        name: "eva".into(),
        admin: false,
    };
    let ana = Person {
        name: "ana".into(),
        admin: false,
    };
    let topic = store
        .start_topic(&eva, "general", "Garden", "Who  has\na rake?")
        .unwrap();
    store.reply(&ana, topic.id, "I do").unwrap();
    store.say(&ana, "lounge", "Morning").unwrap();
    store
        .publish(&ana, None, "Trip plan", "Where we go", "# Trip")
        .unwrap();
    store
        .comment(
            &ana,
            "blog:eva/hello",
            "Hello",
            "/blog/eva/hello",
            "Nice",
            None,
        )
        .unwrap();

    let (status, items) = written(&r, Some("eva"), "eva").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(items.len(), 1, "the first post is the topic: {items:?}");
    assert_eq!(items[0]["kind"], "topic");
    assert_eq!(items[0]["excerpt"], "Who has a rake?");
    assert_eq!(items[0]["url"], format!("/forum/t/{}", topic.id));

    let (_, items) = written(&r, Some("eva"), "ana").await;
    let mut seen: Vec<(&str, &str)> = items
        .iter()
        .map(|i| (i["kind"].as_str().unwrap(), i["url"].as_str().unwrap()))
        .collect();
    seen.sort_unstable();
    let thread = format!("/forum/t/{}", topic.id);
    assert_eq!(
        seen,
        [
            ("article", "/blog/ana/trip-plan"),
            ("message", "/forum/c/lounge"),
            ("reply", "/blog/eva/hello"),
            ("reply", thread.as_str()),
        ]
    );
}

#[actix_web::test]
pub(super) async fn only_someone_signed_in_reads_it() {
    let r = rig();
    assert_eq!(written(&r, None, "eva").await.0, StatusCode::UNAUTHORIZED);
    let (status, items) = written(&r, Some("eva"), "nobody").await;
    assert_eq!((status, items.len()), (StatusCode::OK, 0));
}
