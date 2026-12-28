use super::asking::{ask, refused};
use super::*;

async fn publish(r: &Rig, who: Option<&str>, input: Value) -> Value {
    let query =
        "mutation($in: ArticleInput!) { publishArticle(input: $in) { url article { title } } }";
    ask(r, who, query, json!({ "in": input })).await
}

#[actix_web::test]
pub(super) async fn a_document_lands_on_its_writers_own_blog() {
    let r = rig();
    let doc = json!({
        "title": "Trip plan",
        "summary": "Where we go",
        "body": "# Trip plan\n\n<Callout type=\"note\">Bring water.</Callout>\n",
    });
    let answer = publish(&r, Some("ana"), doc).await;
    let post = &answer["data"]["publishArticle"];
    assert_eq!(post["url"], "/blog/ana/trip-plan", "{answer}");
    assert_eq!(post["article"]["title"], "Trip plan");

    let app = app!(r);
    let page = test::TestRequest::get().uri("/blog/ana/trip-plan");
    let res = test::call_service(&app, page.to_request()).await;
    assert_eq!(res.status(), StatusCode::OK);
    assert!(body_text(res).await.contains("Bring water."));

    let answer = publish(&r, Some("ana"), json!({ "title": " ", "body": "x" })).await;
    assert_eq!(*refused(&answer), 400);
}

#[actix_web::test]
pub(super) async fn publishing_needs_a_person_and_an_open_gate() {
    let r = rig();
    let doc = json!({ "title": "x", "body": "y" });
    assert_eq!(*refused(&publish(&r, None, doc.clone()).await), 401);
    r.open.store(false, Ordering::SeqCst);
    assert_eq!(*refused(&publish(&r, Some("ana"), doc).await), 409);
}
