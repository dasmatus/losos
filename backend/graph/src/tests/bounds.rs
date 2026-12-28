//! One call for one field, and how much text is parsed.

use serde_json::json;

use super::Recorder;
use crate::{Asked, Schema};

#[tokio::test]
async fn a_field_written_twice_calls_its_route_once() {
    let twice = r#"mutation { ...A ...B }
        fragment A on Mutation { save(input: { name: "x" }) { mode } }
        fragment B on Mutation { save(input: { name: "x" }) { free } }"#;
    let recorder = Recorder::new(200, json!({ "mode": "a", "free": 1 }));
    let answer = recorder.ask(twice, json!({})).await;
    assert_eq!(
        answer,
        json!({ "data": { "save": { "mode": "a", "free": 1 } } })
    );
    assert_eq!(*recorder.only_call().target(), "/api/save");
    let named = r#"mutation {
        first: save(input: { name: "x" }) { mode }
        second: save(input: { name: "x" }) { mode }
    }"#;
    let recorder = Recorder::new(200, json!({ "mode": "a" }));
    recorder.ask(named, json!({})).await;
    assert_eq!(recorder.calls.lock().unwrap().len(), 2);
}

#[tokio::test]
async fn a_long_text_is_parsed_only_when_it_is_a_string() {
    let recorder = Recorder::new(200, json!({ "mode": "a" }));
    let filler = "a ".repeat(200 << 10);
    for string in [
        format!("\"{filler}\""),
        format!(r#""""{filler}\""" {filler}""""#),
    ] {
        let ask = format!("mutation {{ apply(text: {string}) {{ mode }} }}");
        let answer = recorder.ask(&ask, json!({})).await;
        assert_eq!(answer["data"]["apply"]["mode"], "a");
    }
    for query in [
        format!("{{ {filler} }}"),
        format!("# \"\n{{ {filler} }}"),
        format!(r#"{{ a(b: "\"") {filler} }}"#),
        format!("mutation {{ {filler} }}"),
    ] {
        let pairs = [("query".to_string(), query)];
        let asked = Asked::from_pairs(pairs).and_then(Asked::read_only).unwrap();
        let schema = Schema::parse(include_str!("box.graphql")).unwrap();
        let response = schema.run(asked, Box::new(recorder.clone())).await;
        assert_eq!(response.errors[0].message, "the query asks for too much");
    }
}

#[tokio::test]
async fn a_refusal_in_plain_text_keeps_its_sentence() {
    let sentence = "Query deserialize error: invalid digit found in string";
    for (body, message) in [
        (sentence, sentence),
        ("<html>", "HTTP 400"),
        ("", "HTTP 400"),
    ] {
        let recorder = Recorder::new(400, json!(body));
        let answer = recorder.ask("{ boxState { mode } }", json!({})).await;
        assert_eq!(answer["errors"][0]["message"], message);
        assert_eq!(answer["errors"][0]["extensions"]["status"], 400);
    }
}

#[tokio::test]
async fn an_answer_that_is_too_large_is_one_refusal() {
    let disks = |mark: &str| json!({ "mode": "a", "disks": vec![json!({ "name": mark.repeat(64) }); 200_000] });
    let ask = "{ boxState { disks { name extra } } }";
    let plain = Recorder::new(200, disks("a")).ask(ask, json!({})).await;
    assert_eq!(
        plain["data"]["boxState"]["disks"].as_array().unwrap().len(),
        200_000
    );
    let spelled = Recorder::new(200, disks("\u{1}")).ask(ask, json!({})).await;
    assert_eq!(spelled["errors"].as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn a_request_with_a_mistake_in_every_field_gets_a_short_list() {
    let mistakes: Vec<String> = (0..3_000).map(|nth| format!("wrong{nth}")).collect();
    let recorder = Recorder::new(200, json!({ "mode": "a" }));
    let answer = recorder
        .ask(&format!("{{ {} }}", mistakes.join(" ")), json!({}))
        .await;
    assert_eq!(answer["errors"].as_array().unwrap().len(), 100);
    assert!(recorder.calls.lock().unwrap().is_empty());
}
