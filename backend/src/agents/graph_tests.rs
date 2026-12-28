//! That each tool can be called as its field of the GraphQL API.

use std::sync::{Arc, Mutex};

use losos_graph::{Answer, Asked, Call, Carried, Carrier, Schema};
use serde_json::{json, Map, Value};

use super::input::Documented;
use super::{Kind, Tool};
use crate::graph_text::GraphText;

/// Keeps every call it is handed, and answers that the route refused.
#[derive(Clone, Default)]
struct Recorder(Arc<Mutex<Vec<Call>>>);

impl Carrier for Recorder {
    fn carry(&self, call: Call) -> Carried {
        self.0.lock().unwrap().push(call);
        Box::pin(async { Answer::new(418, json!({ "error": "only recording" })) })
    }
}

/// Values that fit a JSON schema.
struct Example;

impl Example {
    /// An object with every property, or only the required ones.
    fn object(schema: &Value, whole: bool) -> Value {
        let required = schema["required"].as_array().unwrap();
        let mut out = Map::new();
        for (name, inner) in schema["properties"].as_object().unwrap() {
            if whole || required.iter().any(|needed| needed == name) {
                out.insert(name.clone(), Example::value(inner, whole));
            }
        }
        Value::Object(out)
    }

    fn value(schema: &Value, whole: bool) -> Value {
        match schema["type"].as_str() {
            Some("object") if schema.get("properties").is_some() => Example::object(schema, whole),
            Some("array") => json!([Example::value(&schema["items"], whole)]),
            Some("integer" | "number") => json!(7),
            Some("boolean") => json!(true),
            Some("object") => json!({}),
            _ => json!("x"),
        }
    }
}

#[test]
fn a_field_is_the_tools_name_in_camel_case() {
    assert_eq!(Tool::field("whoami"), "whoami");
    assert_eq!(Tool::field("mail_send"), "mailSend");
    assert_eq!(Tool::field("tag_ask_stop"), "tagAskStop");
}

#[test]
fn every_tool_is_a_field_on_its_own_route() {
    let schema = Schema::parse(GraphText::whole()).unwrap();
    for tool in GraphText::catalogue().tools() {
        let field = Tool::field(tool.name());
        let route = schema.routes().iter().find(|(name, _)| *name == field);
        let (_, route) = route.unwrap_or_else(|| panic!("{} has no field {field}", tool.name()));
        assert_eq!(
            format!("{} {}", route.method(), route.pattern()),
            tool.route(),
            "{field}"
        );
    }
}

#[tokio::test]
async fn every_document_calls_its_route_with_the_listed_arguments() {
    let schema = Schema::parse(GraphText::whole()).unwrap();
    for tool in GraphText::catalogue().tools() {
        let listing = tool.listing();
        for whole in [true, false] {
            let recorder = Recorder::default();
            let mut variables = Example::object(&listing["inputSchema"], whole);
            variables.as_object_mut().unwrap().remove("confirm");
            let asked = Asked::build()
                .query(listing["_meta"]["losos/document"].as_str().unwrap().into())
                .variables(variables)
                .operation_name(None)
                .done();
            let answer = schema.run(asked, Box::new(recorder.clone())).await;
            let calls = recorder.0.lock().unwrap();
            assert_eq!(calls.len(), 1, "{}: {:?}", *tool.name(), answer.errors);
            assert_eq!(calls[0].method(), tool.method(), "{}", *tool.name());
            assert_eq!(*calls[0].pattern(), *tool.path(), "{}", *tool.name());
        }
    }
}

#[test]
fn a_documented_body_holds_what_its_input_type_does() {
    let mut seen = 0;
    for tool in GraphText::catalogue().tools() {
        let Some(Documented::Schema(documented)) = tool.documented() else {
            continue;
        };
        let field = tool.operation().as_ref().unwrap();
        let typed = &field.arguments()["properties"]["input"]["properties"];
        for name in documented["properties"].as_object().unwrap().keys() {
            assert!(typed.get(name).is_some(), "{} has no {name}", tool.name());
        }
        seen += 1;
    }
    assert!(seen > 0);
}

#[test]
fn a_body_in_words_describes_an_input() {
    for tool in GraphText::catalogue().tools() {
        let worded = tool.entry().body().is_some();
        let input = &tool.listing()["inputSchema"]["properties"]["input"];
        assert!(
            !worded || input["description"].is_string(),
            "{}",
            tool.name()
        );
    }
}

#[test]
fn a_document_reads_only_for_a_tool_that_does() {
    for tool in GraphText::catalogue().tools() {
        if tool.operation().as_ref().unwrap().reads() {
            assert_eq!(tool.kind(), Kind::Read, "{}", tool.name());
        }
    }
}

#[test]
fn every_path_id_is_a_required_argument() {
    for tool in GraphText::catalogue().tools() {
        let listing = tool.listing();
        let required = listing["inputSchema"]["required"].as_array().unwrap();
        for param in tool.path_params() {
            let wanted = required.iter().any(|name| name == param);
            assert!(wanted, "{} needs {param}", tool.name());
        }
    }
}

#[test]
fn a_documented_body_replaces_its_input() {
    let catalogue = GraphText::catalogue();
    let listing = catalogue.named("store_install").unwrap().listing();
    let body = &listing["inputSchema"]["properties"]["input"];
    assert_eq!(body["properties"]["target"]["enum"][0], "assistant");
}
