//! Who the endpoint takes a request from, and what it does with one.

use actix_web::http::header::WWW_AUTHENTICATE;
use actix_web::http::StatusCode;
use actix_web::test::TestRequest;
use serde_json::{json, Value};

use super::test_app::TestBox;
use crate::forge::test_box::admin_token;

struct Ask;

impl Ask {
    fn me() -> &'static str {
        "{ me { login } }"
    }

    /// The status of the one refused field, 200 when none was.
    fn status(body: &Value) -> i64 {
        body["errors"][0]["extensions"]["status"]
            .as_i64()
            .unwrap_or(200)
    }
}

#[actix_web::test]
async fn each_caller_is_who_they_were_to_the_routes() {
    let tmp = tempfile::tempdir().unwrap();
    let nginx = TestBox::at(tmp.path(), true);
    let tcp = nginx.other_door();
    let me = || TestBox::post(Ask::me(), &json!({}));

    let reply = nginx.send(me()).await;
    assert_eq!(reply.status(), StatusCode::OK);
    assert_eq!(Ask::status(reply.body()), 401, "nobody");
    assert_eq!(reply.headers().get("cache-control").unwrap(), "no-store");

    let named = || me().insert_header(("x-losos-cloud-user", "eva"));
    let reply = nginx.send(named()).await;
    assert_eq!(
        *reply.body(),
        json!({ "data": { "me": { "login": "eva" } } })
    );
    let reply = tcp.send(named()).await;
    assert_eq!(Ask::status(reply.body()), 401, "anyone can write a header");

    let wrong = me().insert_header(("authorization", "token nonsense"));
    let reply = tcp.send(wrong).await;
    assert_eq!(reply.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(reply.body()["errors"][0]["extensions"]["status"], 401);
    assert!(reply.headers().contains_key(WWW_AUTHENTICATE));

    let made = nginx
        .data(
            "mutation { tokenCreate(input: { name: \"pc\", scopes: [\"read:user\"] }) { token } }",
            json!({}),
        )
        .await;
    let token = format!("token {}", made["tokenCreate"]["token"].as_str().unwrap());
    let reply = tcp
        .send(me().insert_header(("authorization", token.as_str())))
        .await;
    assert_eq!(reply.body()["data"]["me"]["login"], "eva");
    let write = TestBox::post(
        "mutation { repoCreate(input: { name: \"x\" }) { name } }",
        &json!({}),
    );
    let reply = tcp
        .send(write.insert_header(("authorization", token.as_str())))
        .await;
    assert_eq!(Ask::status(reply.body()), 403, "the token only reads");
}

#[actix_web::test]
async fn a_page_of_another_site_cannot_act_for_a_person() {
    let tmp = tempfile::tempdir().unwrap();
    let on = TestBox::at(tmp.path(), true);
    let request = TestBox::post(Ask::me(), &json!({}))
        .insert_header(("x-losos-cloud-user", "eva"))
        .insert_header(("sec-fetch-site", "cross-site"));
    let reply = on.send(request).await;
    assert_eq!(reply.status(), StatusCode::FORBIDDEN);
    assert_eq!(reply.body()["data"], Value::Null);

    let form = TestRequest::post()
        .uri("/api/graphql")
        .insert_header(("x-losos-cloud-user", "eva"))
        .insert_header(("content-type", "text/plain"))
        .set_payload(r#"{"query":"{ me { login } }"}"#);
    let reply = on.send(form).await;
    assert_eq!(reply.status(), StatusCode::UNSUPPORTED_MEDIA_TYPE);
}

#[actix_web::test]
async fn a_box_that_wants_everyone_signed_in_says_nothing_of_its_schema() {
    let tmp = tempfile::tempdir().unwrap();
    let mut state = crate::forge::test_box::state_at(tmp.path());
    state.config_mut().require_sign_in = true;
    let on = TestBox::of(state);
    let reply = on
        .send(TestBox::post("{ __schema { types { name } } }", &json!({})))
        .await;
    assert_eq!(reply.status(), StatusCode::UNAUTHORIZED);
    assert_eq!(reply.body()["data"], Value::Null);
}

#[actix_web::test]
async fn a_get_reads_and_never_writes() {
    let tmp = tempfile::tempdir().unwrap();
    let on = TestBox::at(tmp.path(), true);
    let get = |query: &str| {
        let query: String = url::form_urlencoded::byte_serialize(query.as_bytes()).collect();
        TestRequest::get()
            .uri(&format!("/api/graphql?query={query}"))
            .insert_header(("x-losos-cloud-user", "eva"))
    };
    let reply = on.send(get(Ask::me())).await;
    assert_eq!(reply.body()["data"]["me"]["login"], "eva");
    let write = "mutation { tokenDelete(id: \"1\") }";
    assert_eq!(
        on.send(get(write)).await.status(),
        StatusCode::METHOD_NOT_ALLOWED
    );
    let large = TestRequest::post()
        .uri("/api/graphql")
        .insert_header(("content-type", "application/json"))
        .set_payload(vec![b' '; 3 * 1024 * 1024 + 1]);
    assert_eq!(on.send(large).await.status(), StatusCode::PAYLOAD_TOO_LARGE);
}

#[actix_web::test]
async fn the_address_of_a_clone_is_the_one_the_caller_used() {
    let tmp = tempfile::tempdir().unwrap();
    let on = TestBox::at(tmp.path(), true);
    let make = "mutation { repoCreate(input: { name: \"notes\" }) { clone_url } }";
    let request = TestBox::post(make, &json!({}))
        .insert_header(("host", "kitchen.local"))
        .insert_header(("x-forwarded-proto", "https"))
        .insert_header(("x-losos-cloud-user", "eva"));
    let reply = on.send(request).await;
    assert_eq!(
        reply.body()["data"]["repoCreate"]["clone_url"],
        "https://kitchen.local/repos/eva/notes.git"
    );
}

#[actix_web::test]
async fn changes_happen_in_the_order_they_are_written() {
    let tmp = tempfile::tempdir().unwrap();
    let on = TestBox::at(tmp.path(), false);
    let ensure = format!("token {}", admin_token());
    let query = "mutation { a: adminAccountEnsure(login: \"eva\", input: {}) { login } \
        b: adminRepoEnsure(login: \"eva\", repo: \"one\", input: {}) { name } \
        c: repoEdit(owner: \"eva\", repo: \"one\", input: { name: \"two\" }) { name } \
        d: repoDelete(owner: \"eva\", repo: \"two\") }";
    let request = TestBox::post(query, &json!({}));
    let reply = on
        .send(request.insert_header(("authorization", ensure)))
        .await;
    assert_eq!(
        reply.body()["data"],
        json!({ "a": { "login": "eva" }, "b": { "name": "one" }, "c": { "name": "two" }, "d": true }),
        "{}",
        *reply.body()
    );
}
