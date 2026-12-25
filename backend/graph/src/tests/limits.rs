//! What a request may ask for, and what may come back.

use serde_json::{json, Value};

use super::Recorder;
use crate::{Allowance, Asked, Schema};

/// The query GraphQL tools send to learn a schema.
struct Tool;

impl Tool {
    fn introspection() -> String {
        let mut kind = "kind name".to_string();
        for _ in 0..9 {
            kind = format!("kind name ofType {{ {kind} }}");
        }
        format!(
            "{{ __schema {{ queryType {{ name }} mutationType {{ name }} types {{ ...Full }} \
             directives {{ name description locations args {{ ...In }} }} }} }} \
             fragment Full on __Type {{ kind name description \
             fields(includeDeprecated: true) {{ name description args {{ ...In }} \
             type {{ ...Ref }} isDeprecated deprecationReason }} \
             inputFields {{ ...In }} interfaces {{ ...Ref }} \
             enumValues(includeDeprecated: true) {{ name description }} \
             possibleTypes {{ ...Ref }} }} \
             fragment In on __InputValue {{ name description type {{ ...Ref }} defaultValue }} \
             fragment Ref on __Type {{ {kind} }}"
        )
    }

    fn aliases(field: &str, many: usize) -> String {
        let each = (0..many).map(|nth| format!("a{nth}: {field} "));
        each.collect()
    }

    fn disks(many: usize) -> Value {
        json!({ "mode": "a", "disks": vec![json!({ "name": "sda" }); many] })
    }

    async fn anyone(recorder: &Recorder, query: String) -> Value {
        let schema = Schema::parse(include_str!("box.graphql")).unwrap();
        let asked = Asked {
            query,
            ..Asked::default()
        };
        let carrier = Box::new(recorder.clone());
        let response = schema.run_within(Allowance::anyone(), asked, carrier);
        serde_json::to_value(response.await).unwrap()
    }
}

#[tokio::test]
async fn a_long_chain_of_fragments_does_not_reach_the_end_of_the_stack() {
    let many = 100_000;
    let ring = (0..many).map(|nth| {
        let next = (nth + 1) % many;
        format!("fragment f{nth} on Query{{...f{next}}} ")
    });
    let query = format!("{{...f0}} {}", ring.collect::<String>());
    let recorder = Recorder::new(200, json!({ "mode": "a" }));
    let answer = recorder.ask(&query, json!({})).await;
    let message = &answer["errors"][0]["message"];
    assert_eq!(message, "the query asks for too much");
}

#[tokio::test]
async fn a_long_list_is_paid_for_by_every_field_asked_of_it() {
    let recorder = Recorder::new(200, Tool::disks(2000));
    let fits = format!(
        "{{ boxState {{ disks {{ {} }} }} }}",
        Tool::aliases("name", 400)
    );
    let answer = recorder.ask(&fits, json!({})).await;
    assert_eq!(answer["errors"], Value::Null);
    assert_eq!(answer["data"]["boxState"]["disks"][1999]["a399"], "sda");

    let over = format!(
        "{{ boxState {{ disks {{ {} }} }} }}",
        Tool::aliases("name", 600)
    );
    let answer = recorder.ask(&over, json!({})).await;
    let error = &answer["errors"][0];
    assert_eq!(
        error["message"],
        "the answer is too large: ask for less at once"
    );
    assert_eq!(error["path"], json!(["boxState"]));
}

#[tokio::test]
async fn a_long_text_counts_each_time_it_is_asked_for() {
    let recorder = Recorder::new(200, json!({ "mode": "x".repeat(1 << 20) }));
    let once = recorder.ask("{ boxState { mode } }", json!({})).await;
    assert_eq!(once["errors"], Value::Null);
    let often = format!("{{ boxState {{ {} }} }}", Tool::aliases("mode", 100));
    let answer = recorder.ask(&often, json!({})).await;
    assert!(answer["errors"].is_array());
}

#[tokio::test]
async fn a_tool_may_read_the_schema_and_nobody_may_multiply_it() {
    let recorder = Recorder::new(200, json!({}));
    let answer = recorder.ask(&Tool::introspection(), json!({})).await;
    assert_eq!(answer["errors"], Value::Null);
    assert!(answer["data"]["__schema"]["types"].is_array());

    let wide = Tool::aliases("name", 500);
    for query in [
        format!("{{ __schema {{ types {{ {wide} }} }} }}"),
        "{ __schema { types { fields { type { fields { name } } } } } }".to_string(),
    ] {
        let answer = recorder.ask(&query, json!({})).await;
        let message = &answer["errors"][0]["message"];
        assert_eq!(message, "the query asks for too much");
    }
}

#[tokio::test]
async fn a_caller_nobody_knows_gets_a_page_and_no_schema() {
    let recorder = Recorder::new(200, Tool::disks(500));
    let page = "{ boxState { mode disks { name } } }".to_string();
    let answer = Tool::anyone(&recorder, page).await;
    assert_eq!(answer["data"]["boxState"]["disks"][499]["name"], "sda");

    let wide = Tool::aliases("name", 150);
    for query in [
        "{ __type(name: \"State\") { name } }".to_string(),
        format!("{{ boxState {{ {wide} }} }}"),
        format!(
            "{{ boxState {{ disks {{ {} }} }} }}",
            Tool::aliases("name", 250)
        ),
    ] {
        let answer = Tool::anyone(&recorder, query).await;
        assert!(answer["errors"].is_array(), "{answer}");
    }
    let recorder = Recorder::new(200, Tool::disks(3000));
    let query = format!("{{ boxState {{ disks {{ {wide} }} }} }}");
    let answer = Tool::anyone(&recorder, query).await;
    let message = &answer["errors"][0]["message"];
    assert_eq!(message, "the answer is too large: ask for less at once");
}

#[tokio::test]
async fn a_long_argument_counts_wherever_it_is_named() {
    let recorder = Recorder::new(200, json!({ "mode": "a" }));
    let named = |many: usize| {
        let each = "$long ".repeat(many);
        format!("query($long: String) {{ job(id: [{each}]) {{ mode }} }}")
    };
    let long = json!({ "long": "x".repeat(100_000) });
    let answer = recorder.ask(&named(15_000), long.clone()).await;
    let message = &answer["errors"][0]["message"];
    assert_eq!(message, "the query asks for too much");

    let default = format!(
        "query($long: String = \"{}\") {{ job(id: \"a\") {{ mode @skip(if: [{}]) }} }}",
        "x".repeat(100_000),
        "$long ".repeat(1000)
    );
    let answer = recorder.ask(&default, json!({})).await;
    let message = &answer["errors"][0]["message"];
    assert_eq!(message, "the query asks for too much");

    let once = "mutation($long: String!) { apply(text: $long) { mode } }";
    let large = json!({ "long": "x".repeat(30 << 20) });
    let answer = recorder.ask(once, large).await;
    assert_eq!(answer["errors"], Value::Null);
}

#[tokio::test]
async fn an_alias_is_a_name_and_fragments_are_few() {
    let recorder = Recorder::new(200, json!({ "mode": "a" }));
    let many = (0..200).map(|nth| format!("fragment f{nth} on State {{ mode }} "));
    for query in [
        format!("{{ boxState {{ {}: mode }} }}", "a".repeat(65)),
        format!("{{ boxState {{ ...f0 }} }} {}", many.collect::<String>()),
    ] {
        let answer = recorder.ask(&query, json!({})).await;
        let message = &answer["errors"][0]["message"];
        assert_eq!(message, "the query asks for too much");
    }
}
