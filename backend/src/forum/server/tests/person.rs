use super::asking::{ask, refused};
use super::*;

/// What `asker` gets for `name`: the status and the items.
async fn written(r: &Rig, asker: Option<&str>, name: &str) -> (Value, Vec<Value>) {
    let query = "query($name: String!) { writtenBy(name: $name) { kind title excerpt url at } }";
    let answer = ask(r, asker, query, json!({ "name": name })).await;
    let items = answer["data"]["writtenBy"].as_array().cloned();
    let status = items
        .as_ref()
        .map_or_else(|| refused(&answer).clone(), |_| json!(200));
    (status, items.unwrap_or_default())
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
    assert_eq!(status, 200);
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
    assert_eq!(written(&r, None, "eva").await.0, 401);
    let (status, items) = written(&r, Some("eva"), "nobody").await;
    assert_eq!((status, items.len()), (json!(200), 0));
}
