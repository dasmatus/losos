use super::asking::{ask, posted, refused, sent};
use super::*;
use std::fmt::Write as _;

/// Every field of the type a schema names, asked for all the way down.
fn everything(types: &Value, name: &str) -> String {
    let all = types.as_array().unwrap();
    let ty = all.iter().find(|ty| ty["name"] == name).unwrap();
    let Some(fields) = ty["fields"].as_array() else {
        return String::new();
    };
    let inside = fields.iter().fold(String::new(), |mut out, field| {
        let mut of = &field["type"];
        while !of["ofType"].is_null() {
            of = &of["ofType"];
        }
        let deeper = everything(types, of["name"].as_str().unwrap());
        let _ = write!(out, " {}{deeper}", field["name"].as_str().unwrap());
        out
    });
    format!(" {{{inside} }}")
}

async fn types(r: &Rig) -> Value {
    let query = "{ __schema { types { name fields { name type \
                 { name ofType { name ofType { name ofType { name } } } } } } } }";
    ask(r, Some("ana"), query, json!({})).await["data"]["__schema"]["types"].take()
}

#[actix_web::test]
async fn every_field_has_a_route_and_every_route_a_field() {
    let schema = Graph::schema().unwrap();
    let mut asked: Vec<_> = schema
        .routes()
        .iter()
        .map(|(_, route)| (route.method.clone(), route.pattern.clone()))
        .collect();
    let mut answered: Vec<_> = Route::all()
        .map(Route::spelled)
        .map(|(method, path)| (method.to_string(), path.to_string()))
        .to_vec();
    asked.sort();
    answered.sort();
    assert_eq!(asked, answered);
}

#[actix_web::test]
async fn the_real_answers_hold_everything_the_schema_promises() {
    let r = rig();
    let types = types(&r).await;
    let all = |name: &str| everything(&types, name);
    let writes = format!(
        "mutation {{
           startTopic(input: {{ category: \"general\", title: \"Garden\", body: \"Who?\" }}) {}
           reply(id: 1, input: {{ body: \"Me\" }}) {}
           comment(input: {{ ref: \"blog:ana/x\", title: \"X\", body: \"Nice\" }}) {}
           publishArticle(input: {{ title: \"Trip plan\", body: \"# Trip\" }}) {}
         }}",
        all("Topic"),
        all("Post"),
        all("Commented"),
        all("Published"),
    );
    let answer = ask(&r, Some("ana"), &writes, json!({})).await;
    assert_eq!(answer["errors"], Value::Null, "{answer}");
    assert_eq!(answer["data"]["startTopic"]["id"], 1);
    let reads = format!(
        "{{ status {} categories {} category(slug: \"general\") {} topic(id: 1) {}
           comments(ref: \"blog:ana/x\") {} nothing: comments(ref: \"blog:ana/y\") {}
           writtenBy(name: \"ana\") {} }}",
        all("Status"),
        all("Category"),
        all("CategoryPage"),
        all("TopicPage"),
        all("Comments"),
        all("Comments"),
        all("Written"),
    );
    let answer = ask(&r, Some("ana"), &reads, json!({})).await;
    assert_eq!(answer["errors"], Value::Null, "{answer}");
    let data = &answer["data"];
    assert_eq!(data["status"]["me"], "ana");
    assert_eq!(data["topic"]["posts"][1]["body"], "Me");
    assert_eq!(data["category"]["topics"][0]["replies"], 1);
    assert_eq!(data["nothing"], json!({ "topic": null, "posts": [] }));
}

#[actix_web::test]
async fn lists_come_a_page_at_a_time() {
    let r = rig();
    let ana = Person {
        name: "ana".into(),
        admin: false,
    };
    let topic = r.forum.store.start_topic(&ana, "general", "Long", "0");
    let id = topic.unwrap().id;
    for n in 1..=30 {
        r.forum.store.reply(&ana, id, &n.to_string()).unwrap();
    }
    let query = "query($page: Int) { topic(id: 1, page: $page) { posts { body } } }";
    let answer = ask(&r, None, query, json!({ "page": 1 })).await;
    let posts = &answer["data"]["topic"]["posts"];
    assert_eq!(*posts, json!([{ "body": "30" }]), "{answer}");
}

#[actix_web::test]
async fn a_visitor_reads_and_does_not_write() {
    let r = rig();
    let topic = "mutation { startTopic(input: { category: \"general\", title: \"x\", body: \"y\" }) { id } }";
    assert_eq!(*refused(&ask(&r, None, topic, json!({})).await), 401);
    let answer = ask(&r, None, "{ categories { slug } }", json!({})).await;
    assert_eq!(answer["data"]["categories"][0]["slug"], "general");
    let missing = "{ category(slug: \"nowhere\") { topics { id } } }";
    assert_eq!(*refused(&ask(&r, None, missing, json!({})).await), 404);

    let long = format!("{{ status {{ open }} }} #{}", "x".repeat(20_000));
    let (status, _) = sent(&r, None, posted(&long, &json!({}))).await;
    assert_eq!(status, 401);
    let (status, _) = sent(&r, Some("ana"), posted(&long, &json!({}))).await;
    assert_eq!(status, 200);
}

#[actix_web::test]
async fn another_site_cannot_change_anything() {
    let r = rig();
    let topic = "mutation { startTopic(input: { category: \"general\", title: \"x\", body: \"y\" }) { id } }";
    let forged = posted(topic, &json!({})).insert_header(("sec-fetch-site", "cross-site"));
    let (_, answer) = sent(&r, Some("ana"), forged).await;
    assert_eq!(*refused(&answer), 403, "{answer}");

    let text = test::TestRequest::post()
        .uri("/api/forum/graphql")
        .insert_header(("content-type", "text/plain"))
        .set_payload(json!({ "query": topic }).to_string());
    assert_eq!(sent(&r, Some("ana"), text).await.0, 415);

    let link: String = url::form_urlencoded::byte_serialize(topic.as_bytes()).collect();
    let get = test::TestRequest::get().uri(&format!("/api/forum/graphql?query={link}"));
    assert_eq!(sent(&r, Some("ana"), get).await.0, 405);
    assert_eq!(r.forum.store.topics("general", 0).unwrap().len(), 0);
}

#[actix_web::test]
async fn the_old_addresses_are_gone() {
    let r = rig();
    let app = app!(r);
    for path in ["status", "categories", "comments?ref=x", "people/ana"] {
        let req = test::TestRequest::get().uri(&format!("/api/forum/{path}"));
        let res = test::call_service(&app, req.to_request()).await;
        assert_eq!(res.status(), StatusCode::NOT_FOUND, "{path}");
    }
}

#[actix_web::test]
async fn a_visitor_asks_for_less_than_a_person() {
    let r = rig();
    let long = format!("{{ status {{ {} }} }}", "open ".repeat(201));
    for query in [long.as_str(), "{ __schema { queryType { name } } }"] {
        let answer = ask(&r, None, query, json!({})).await;
        assert!(answer["errors"].is_array(), "{answer}");
        let answer = ask(&r, Some("ana"), query, json!({})).await;
        assert_eq!(answer["errors"], Value::Null, "{answer}");
    }
}
