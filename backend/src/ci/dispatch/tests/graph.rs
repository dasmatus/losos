//! Mesh CI's part of the box's GraphQL schema over the page socket's real
//! routes: whatever `ci.graphql` calls non-null, they answer.

use super::*;
use actix_web::{http::Method, test as service, web, App};
use losos_graph::{Answer, Asked, Call, Carried, Carrier, Payload, Schema};
use serde_json::Value;
use std::collections::BTreeSet;

/// Lososd's place in a test: carries a field's call to the page routes as
/// the plugin does, for an administrator or for anyone else.
#[derive(Clone)]
struct Page {
    ci: Arc<Ci>,
    admin: bool,
}

impl Carrier for Page {
    fn carry(&self, call: Call) -> Carried {
        let page = self.clone();
        // actix's service stays on its thread, so the call is over by here.
        let answer = std::thread::spawn(move || page.answer(call));
        Box::pin(std::future::ready(answer.join().unwrap()))
    }
}

impl Page {
    fn schema() -> Schema {
        Schema::parse(include_str!("../../../../graphql/ci.graphql")).unwrap()
    }

    fn answer(self, call: Call) -> Answer {
        actix_web::rt::System::new().block_on(async move {
            let app = App::new()
                .app_data(web::Data::new(self.ci))
                .configure(crate::ci::api::Page::routes);
            let app = service::init_service(app).await;
            let request = service::TestRequest::default()
                .method(Method::from_bytes(call.method.as_bytes()).unwrap())
                .uri(call.target.strip_prefix("/api").unwrap())
                .insert_header(("X-Losos-Person", "matus"))
                .insert_header(("X-Losos-Admin", if self.admin { "1" } else { "0" }));
            let request = match call.payload {
                Payload::None => request,
                Payload::Json(body) => request.set_json(body),
                Payload::Text(text) => request.set_payload(text),
            };
            let response = service::call_service(&app, request.to_request()).await;
            let status = response.status().as_u16();
            let body = service::read_body(response).await;
            let body = serde_json::from_slice(&body).unwrap_or_default();
            Answer { status, body }
        })
    }

    fn ask(&self, query: &str) -> Value {
        let asked = Asked {
            query: query.to_string(),
            ..Asked::default()
        };
        let schema = Page::schema();
        let answer = schema.run(asked, Box::new(self.clone()));
        let answer = actix_web::rt::System::new().block_on(answer);
        serde_json::to_value(answer).unwrap()
    }

    /// Everything a root field can say, from `"query"` or `"mutation"`.
    fn all(&self, kind: &str, field: &str, arguments: &str) -> Value {
        let root = if kind == "query" { "Query" } else { "Mutation" };
        let wanted = self.selection(root, Some(field), arguments);
        let mut answer = self.ask(&format!("{kind} {wanted}"));
        assert_eq!(answer.get("errors"), None, "{field}: {answer}");
        answer["data"][field].take()
    }

    /// The fields of a type, or `only` one of them, with all below them.
    fn selection(&self, of: &str, only: Option<&str>, arguments: &str) -> String {
        let shape = "kind name ofType { kind name ofType { kind name ofType { kind name } } }";
        let about =
            format!("{{ __type(name: \"{of}\") {{ fields {{ name type {{ {shape} }} }} }} }}");
        let answer = self.ask(&about);
        let fields = answer["data"]["__type"]["fields"].as_array().unwrap();
        let mut picked = String::new();
        for field in fields {
            let name = field["name"].as_str().unwrap();
            if only.is_some_and(|wanted| wanted != name) {
                continue;
            }
            let mut ty = &field["type"];
            while !ty["ofType"].is_null() {
                ty = &ty["ofType"];
            }
            picked.extend([" ", name, arguments]);
            if ty["kind"] == "OBJECT" {
                picked += &self.selection(ty["name"].as_str().unwrap(), None, "");
            }
        }
        assert_ne!(picked, "", "{of} has no {only:?}");
        format!(" {{{picked} }}")
    }

    /// The HTTP status a refused field's error carries.
    fn refusal(&self, query: &str) -> Value {
        self.ask(query)["errors"][0]["extensions"]["status"].take()
    }
}

#[test]
fn the_page_routes_answer_all_the_schema_promises() {
    let (mut ci, mesh, _forge, dir) = setup(true);
    ci.window = None;
    let run = ci.on_event(&push()).unwrap()[0];
    let ci = Arc::new(ci);
    let (admin, page_ci) = (true, ci.clone());
    let page = Page { ci: page_ci, admin };
    let mut asked = BTreeSet::new();
    let mut all = |kind, field: &str, arguments: &str| {
        asked.insert(field.to_string());
        page.all(kind, field, arguments)
    };

    assert_eq!(all("query", "ciOverview", "")["window"], json!(null));
    // A run nobody finished: no end, and jobs nobody took.
    let detail = all("query", "ciRunRead", &format!("(id: {run})"));
    assert_eq!(detail["finished"], json!(null));
    let local = ci.claim(0).unwrap().unwrap();
    ci.keep_artifact("box", &local.id, "site", b"hello")
        .unwrap();
    let done = Report {
        log: "here\n".into(),
        state: Some(State::Success),
        exit_code: Some(0),
        outputs: None,
    };
    ci.report("box", &local.id, &done).unwrap();
    let mut outputs = Map::new();
    outputs.insert("version".into(), json!("1.2"));
    mesh.finish("build", State::Success, Some(&outputs));
    ci.tick().unwrap();
    mesh.finish("test", State::Failure, None);
    ci.tick().unwrap();

    let detail = all("query", "ciRunRead", &format!("(id: {run})"));
    assert_eq!(detail["state"], "failure");
    assert_eq!(detail["artifacts"][0]["name"], "site");
    let jobs = detail["jobs"].as_array().unwrap();
    assert!(jobs.iter().any(|job| job["matrix"] == json!({ "part": 1 })));
    assert!(jobs.iter().any(|job| job["outputs"] == json!(outputs)));
    let runs = all(
        "query",
        "ciRuns",
        r#"(owner: "matus", repo: "site", limit: 5)"#,
    );
    assert_eq!(runs["runs"][0]["id"], run);
    assert_eq!(
        all("query", "ciRuns", &format!("(before: {run})"))["runs"],
        json!([])
    );
    let log = all("query", "ciJobLog", &format!("(id: {}, from: 2)", local.id));
    assert_eq!(log["from"], 2);
    let listed = all("query", "ciWorkflows", r#"(owner: "matus", repo: "site")"#);
    assert_eq!(listed["workflows"][0]["name"], "CI");

    let lent = all("mutation", "ciRunnerLend", r#"(input: { lend: "never" })"#);
    assert_eq!(lent["lend"], "never");
    let again = all("mutation", "ciRunRerun", &format!("(id: {run})"));
    let stopped = all("mutation", "ciRunCancel", &format!("(id: {})", again["id"]));
    assert_eq!(stopped, again);
    let by_hand = r#"owner: "matus", repo: "site", workflow: ".github/workflows/ci.yml""#;
    for branch in ["", ", ref: null", r#", ref: "main""#] {
        let started = all(
            "mutation",
            "ciDispatch",
            &format!("(input: {{ {by_hand}{branch} }})"),
        );
        assert!(started["id"].as_i64() > again["id"].as_i64());
    }

    let schema = Page::schema();
    let fields: BTreeSet<String> = schema.routes().iter().map(|pair| pair.0.clone()).collect();
    assert_eq!(asked, fields, "a field nothing here asks for");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn the_window_is_said_and_a_refusal_keeps_its_status() {
    let (ci, _mesh, _forge, dir) = setup(false);
    let page = Page {
        ci: Arc::new(ci),
        admin: false,
    };
    let overview = page.all("query", "ciOverview", "");
    let window = json!({ "start": "23:00", "end": "07:00" });
    assert_eq!(overview["window"], window);
    assert_eq!(overview["canChange"], false);
    assert_eq!(page.refusal("{ ciRunRead(id: 99) { id } }"), 404);
    let lend = r#"mutation { ciRunnerLend(input: { lend: "always" }) { lend } }"#;
    assert_eq!(page.refusal(lend), 403);
    let _ = std::fs::remove_dir_all(dir);
}
