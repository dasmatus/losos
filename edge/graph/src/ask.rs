//! One call of a route as a GraphQL request, and its answer as the route
//! would have given it.

use serde_json::{json, Map, Value};

use crate::shape::Shapes;
use crate::who::Who;

/// A request to POST to [`crate::EdgeGraph::path`] as `application/json`.
pub struct Ask {
    body: String,
    field: String,
    holds: String,
    shapes: Shapes,
}

/// What came of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reply {
    /// The route's status and body.
    Answer { status: u16, body: String },
    /// The edge ran nothing: it has no GraphQL, or not this field. The route
    /// itself can be called instead.
    NoGraph,
}

impl Shapes {
    pub(crate) fn ask(&self, name: &str, body: &Value, who: Who<'_>) -> Option<Ask> {
        let (root, field) = self.root(name)?;
        let picked = self.selection(field.holds());
        let operation = root.to_lowercase();
        let (query, variables) = match field.input() {
            Some(input) => (
                format!("{operation}($input: {input}) {{ {name}(input: $input){picked} }}"),
                json!({ "input": Ask::input(body) }),
            ),
            None => (format!("{operation} {{ {name}{picked} }}"), json!({})),
        };
        let request = json!({ "query": query, "variables": variables, "extensions": who });
        Some(Ask {
            body: request.to_string(),
            field: name.to_string(),
            holds: field.holds().to_string(),
            shapes: self.clone(),
        })
    }
}

impl Ask {
    /// What to POST.
    #[must_use]
    pub fn body(&self) -> &str {
        &self.body
    }

    /// A route's body without the credentials.
    fn input(body: &Value) -> Value {
        let mut input = body.as_object().cloned().unwrap_or_default();
        for name in ["appliance_id", "token"] {
            input.shift_remove(name);
        }
        Value::Object(input)
    }

    /// Reads the edge's answer to the request.
    #[must_use]
    pub fn read(&self, status: u16, body: &str) -> Reply {
        match status {
            // Nothing ran: no such address, or a request the edge's schema
            // does not take, which it answers with a 400.
            400 | 404 | 405 | 415 => return Reply::NoGraph,
            200 => {}
            // GraphQL says yes with a 200 alone: this is not the edge.
            201..=399 => return Reply::answer(502, "the edge's answer is not GraphQL"),
            _ => return Reply::answer(status, body),
        }
        let Ok(Value::Object(mut said)) = serde_json::from_str(body) else {
            return Reply::answer(502, "the edge's answer is not GraphQL");
        };
        if let Some(error) = said.get("errors").and_then(|errors| errors.get(0)) {
            return Reply::refusal(error);
        }
        let found = said
            .get_mut("data")
            .and_then(|data| data.get_mut(&self.field));
        match found.map(Value::take) {
            Some(Value::Bool(true)) => Reply::answer(204, ""),
            Some(value) => {
                let value = self.shapes.restore(&self.holds, value);
                let empty = value.as_object().is_some_and(Map::is_empty);
                if empty && !self.shapes.selection(&self.holds).is_empty() {
                    // Every field was left out: the route had nothing to say.
                    return Reply::answer(204, "");
                }
                Reply::answer(200, &value.to_string())
            }
            None => Reply::answer(502, "the edge's answer is not GraphQL"),
        }
    }
}

impl Reply {
    fn answer(status: u16, body: &str) -> Reply {
        let body = body.to_string();
        Reply::Answer { status, body }
    }

    /// A route was called and this is its refusal, or, without a status, an
    /// answer the schema does not fit. The route may have done its work
    /// then, so it is never asked again.
    fn refusal(error: &Value) -> Reply {
        let Some(message) = error.get("message").and_then(Value::as_str) else {
            return Reply::answer(502, "the edge's answer is not GraphQL");
        };
        let mut details: Map<String, Value> = error
            .get("extensions")
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        let status = details
            .shift_remove("status")
            .and_then(|status| u16::try_from(status.as_u64()?).ok());
        let Some(status) = status else {
            return Reply::answer(502, message);
        };
        if details.is_empty() {
            // `HTTP 503` is GraphQL's sentence for a refusal without one.
            let silent = message == format!("HTTP {status}");
            let message = if silent { "" } else { message };
            return Reply::answer(status, message);
        }
        details.insert("error".to_string(), json!(message));
        Reply::answer(status, &Value::Object(details).to_string())
    }
}
