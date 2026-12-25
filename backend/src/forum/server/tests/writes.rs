use super::asking::{ask, posted, refused, sent};
use super::*;

/// Every change the schema has, each one that would work for `ana`.
fn writes() -> [&'static str; 4] {
    [
        "mutation { startTopic(input: { category: \"general\", title: \"x\", body: \"y\" }) { id } }",
        "mutation { reply(id: 1, input: { body: \"y\" }) { id } }",
        "mutation { comment(input: { ref: \"blog:ana/x\", title: \"x\", body: \"y\" }) { post { id } } }",
        "mutation { publishArticle(input: { title: \"x\", body: \"y\" }) { url } }",
    ]
}

/// A forum with one topic, and how many posts and articles it holds.
async fn held(r: &Rig) -> (usize, usize, usize) {
    let query =
        "{ categories { posts } topic(id: 1) { posts { id } } writtenBy(name: \"ana\") { title } }";
    let answer = ask(r, Some("ana"), query, json!({})).await;
    let categories = answer["data"]["categories"].as_array().unwrap();
    let posts = categories.iter().map(|one| one["posts"].as_u64().unwrap());
    let long = |at: &Value| at.as_array().unwrap().len();
    (
        usize::try_from(posts.sum::<u64>()).unwrap(),
        long(&answer["data"]["topic"]["posts"]),
        long(&answer["data"]["writtenBy"]),
    )
}

#[actix_web::test]
async fn every_change_keeps_the_same_three_rules() {
    let r = rig();
    ask(&r, Some("ana"), writes()[0], json!({})).await;
    let before = held(&r).await;
    for write in writes() {
        let answer = ask(&r, None, write, json!({})).await;
        assert_eq!(*refused(&answer), 401, "{write}: {answer}");

        let forged = posted(write, &json!({})).insert_header(("sec-fetch-site", "cross-site"));
        let (_, answer) = sent(&r, Some("ana"), forged).await;
        assert_eq!(*refused(&answer), 403, "{write}: {answer}");

        r.open.store(false, Ordering::SeqCst);
        let answer = ask(&r, Some("ana"), write, json!({})).await;
        r.open.store(true, Ordering::SeqCst);
        assert_eq!(*refused(&answer), 409, "{write}: {answer}");
        let error = &answer["errors"][0];
        assert_eq!(error["extensions"]["reason"], "secondaryPath");
        let said = "the box's connection does not allow writing";
        assert_eq!(error["message"], said);
    }
    assert_eq!(held(&r).await, before);
}

#[actix_web::test]
async fn a_refused_change_leaves_the_one_before_it() {
    let r = rig();
    let two =
        "mutation { startTopic(input: { category: \"general\", title: \"x\", body: \"y\" }) { id }
               reply(id: 999, input: { body: \"y\" }) { id } }";
    let answer = ask(&r, Some("ana"), two, json!({})).await;
    assert_eq!(*refused(&answer), 404, "{answer}");
    assert_eq!(answer["errors"][0]["path"], json!(["reply"]));
    assert_eq!(answer["data"]["startTopic"]["id"], 1);
    assert_eq!(r.forum.store.topics("general", 0).unwrap().len(), 1);
}

#[actix_web::test]
async fn a_link_cannot_hide_a_change_behind_a_query() {
    let r = rig();
    let both = format!("query A {{ status {{ open }} }} {}", writes()[0]);
    let both = both.replace("mutation {", "mutation B {");
    let link: String = url::form_urlencoded::byte_serialize(both.as_bytes()).collect();
    for name in ["A", "B"] {
        let uri = format!("/api/forum/graphql?operationName={name}&query={link}");
        let (status, _) = sent(&r, Some("ana"), test::TestRequest::get().uri(&uri)).await;
        assert_eq!(status, 405, "{name}");
    }
    assert_eq!(r.forum.store.topics("general", 0).unwrap().len(), 0);
}

#[actix_web::test]
async fn a_null_is_an_argument_left_out() {
    let r = rig();
    let article = "mutation($input: ArticleInput!) { publishArticle(input: $input) { url } }";
    let input = json!({ "input": { "title": "Trip", "body": "x", "slug": null, "summary": null } });
    let answer = ask(&r, Some("ana"), article, input).await;
    assert_eq!(answer["data"]["publishArticle"]["url"], "/blog/ana/trip");
    let comment = "mutation($input: CommentInput!) { comment(input: $input) { post { topic } } }";
    let input = json!({ "input": { "ref": "blog:ana/trip", "title": "Trip", "body": "y", "url": null, "author": null } });
    let answer = ask(&r, Some("ana"), comment, input).await;
    assert_eq!(answer["errors"], Value::Null, "{answer}");
    let read = "query($page: Int) { topic(id: 1, page: $page) { posts { body } } }";
    let answer = ask(&r, None, read, json!({ "page": null })).await;
    assert_eq!(answer["data"]["topic"]["posts"][0]["body"], "y", "{answer}");

    let untitled = json!({ "input": { "body": "x" } });
    let answer = ask(&r, Some("ana"), article, untitled).await;
    assert_ne!(answer["errors"], Value::Null, "{answer}");
}
