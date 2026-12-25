use crate::logs::server::tests::{reader, SpareKey};
use crate::logs::server::Reader;
use actix_web::test::{self, TestRequest};
use actix_web::App;
use serde_json::{json, Value};

/// The fields the Logs page reads.
fn page() -> &'static str {
    "sources unit older newer error \
    lines { cursor date time stamp unit pid priority message }"
}

fn asking(query: &str) -> TestRequest {
    TestRequest::post()
        .uri("/api/logs/graphql")
        .set_json(json!({ "query": query }))
}

async fn send(dir: &std::path::Path, request: TestRequest) -> (u16, Value) {
    let app = test::init_service(App::new().app_data(reader(dir)).configure(Reader::routes)).await;
    let response = test::call_service(&app, request.to_request()).await;
    let status = response.status().as_u16();
    let body = test::read_body(response).await;
    (status, serde_json::from_slice(&body).unwrap_or(Value::Null))
}

fn admin(request: TestRequest) -> TestRequest {
    request.insert_header((
        "Authorization",
        format!("Bearer {}", SpareKey::Given.text()),
    ))
}

fn args(dir: &std::path::Path) -> String {
    std::fs::read_to_string(dir.join("args")).unwrap()
}

#[actix_web::test]
async fn nobody_is_refused_before_the_request_is_read() {
    let dir = tempfile::tempdir().unwrap();
    let nonsense = TestRequest::post()
        .uri("/api/logs/graphql")
        .set_payload("not a request");
    let refused = json!({ "error": "signIn" });
    assert_eq!(send(dir.path(), nonsense).await, (401, refused.clone()));
    let wrong = asking("{ logs { unit } }").insert_header(("Authorization", "Bearer wrong"));
    assert_eq!(send(dir.path(), wrong).await, (401, refused));
    assert!(!dir.path().join("args").exists());
}

#[actix_web::test]
async fn a_person_who_is_no_administrator_gets_no_line() {
    let dir = tempfile::tempdir().unwrap();
    let guest = asking("{ logs { unit } }")
        .insert_header(("Remote-User", "guest"))
        .insert_header(("Remote-Groups", "losos-viewers"));
    let (status, body) = send(dir.path(), guest).await;
    assert_eq!((status, &body["data"]), (200, &Value::Null));
    assert_eq!(body["errors"][0]["message"], "adminOnly");
    assert_eq!(body["errors"][0]["extensions"]["status"], 403);
    assert!(!dir.path().join("args").exists());
}

#[actix_web::test]
async fn lines_come_oldest_first_and_redacted() {
    let dir = tempfile::tempdir().unwrap();
    let page = page();
    let query = format!(r#"{{ logs(unit: "lososd", priority: 5, span: "hour") {{ {page} }} }}"#);
    let matus = asking(&query)
        .insert_header(("Remote-User", "matus"))
        .insert_header(("Remote-Groups", "losos-owner,losos-admins"));
    let (status, body) = send(dir.path(), matus).await;
    assert_eq!((status, &body["errors"]), (200, &Value::Null), "{body}");
    let page = &body["data"]["logs"];
    assert_eq!(page["lines"][0]["message"], "starting");
    assert_eq!(page["lines"][1]["message"], "token=[hidden] up");
    assert_eq!(page["lines"][1]["pid"], 42);
    assert_eq!(page["newer"], "s=1;i=2");
    assert_eq!(page["sources"], json!(["lososd", "losos", "everything"]));
    let args = args(dir.path());
    for want in ["--priority=5", "--since=-1h", "--unit=lososd.service"] {
        assert!(args.contains(want), "{args}");
    }
}

#[actix_web::test]
async fn a_get_reads_with_the_readers_defaults() {
    let dir = tempfile::tempdir().unwrap();
    let get = TestRequest::get().uri("/api/logs/graphql?query=%7Blogs%7Bunit%7D%7D");
    let (status, body) = send(dir.path(), admin(get)).await;
    assert_eq!(
        (status, &body["data"]["logs"]["unit"]),
        (200, &json!("lososd"))
    );
}

#[actix_web::test]
async fn a_cursor_and_a_search_arrive_as_they_were_written() {
    let dir = tempfile::tempdir().unwrap();
    let query = r#"{ logs(after: "s=1;i=1", q: "TOKEN=[hidden] up") { lines { message } } }"#;
    let (_, body) = send(dir.path(), admin(asking(query))).await;
    let lines = &body["data"]["logs"]["lines"];
    assert_eq!(
        *lines,
        json!([{ "message": "token=[hidden] up" }]),
        "{body}"
    );
    let args = args(dir.path());
    assert!(args.contains("s=1;i=1"), "{args}");
}

#[actix_web::test]
async fn bad_filters_are_refused() {
    let dir = tempfile::tempdir().unwrap();
    for bad in [
        r#"unit: "*""#,
        "priority: 9",
        r#"span: "year""#,
        r#"before: "--merge""#,
        "limit: 0",
    ] {
        let query = format!("{{ logs({bad}) {{ unit }} }}");
        let (_, body) = send(dir.path(), admin(asking(&query))).await;
        let status = &body["errors"][0]["extensions"]["status"];
        assert_eq!(*status, 400, "{bad}: {body}");
    }
}
