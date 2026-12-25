//! The shapes of the server's answers: JSON-RPC replies and tool results.

use serde_json::{json, Value};

use crate::envelope::Answer;

/// Builds the server's answers.
pub(super) struct Reply;

impl Reply {
    pub(super) fn ok(id: &Value, result: &Value) -> Value {
        json!({ "jsonrpc": "2.0", "id": id, "result": result })
    }

    pub(super) fn failure(id: &Value, code: i64, message: &str) -> Value {
        json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
    }

    /// A message without an id or a method: a notification or an answer to
    /// a request this server never makes go unanswered; the rest is junk.
    pub(super) fn unasked(message: &Value) -> Option<Value> {
        match (message.get("id"), message.get("method")) {
            (None, Some(_)) => None,
            (Some(_), None)
                if message.get("result").is_some() || message.get("error").is_some() =>
            {
                None
            }
            (id, _) => Some(Reply::failure(
                id.unwrap_or(&Value::Null),
                -32600,
                "invalid request",
            )),
        }
    }

    /// A tool's answer: the text for the agent, the same data as structured
    /// content where it is an object, and whether it failed.
    pub(super) fn tool(text: &str, data: Option<Value>, error: bool) -> Value {
        let mut result = json!({ "content": [{ "type": "text", "text": text }], "isError": error });
        if let Some(data @ Value::Object(_)) = data {
            result["structuredContent"] = data;
        }
        result
    }

    pub(super) fn tool_error(text: &str) -> Value {
        Reply::tool(text, None, true)
    }

    pub(super) fn problem_text(problem: &crate::problem::Problem) -> String {
        match problem.hint() {
            Some(help) => format!("{problem} {help}"),
            None => problem.to_string(),
        }
    }

    /// The box's answer as a tool result. A feature that is off answers 200
    /// with `available: false` and the reason: the agent hears a failure.
    pub(super) fn answer(answer: Answer) -> Value {
        if !answer.ok() {
            return Reply::tool_error(&answer.error_text());
        }
        let off = answer.body().get("available") == Some(&Value::Bool(false));
        let text = match answer.body() {
            Value::String(text) => text.clone(),
            body => serde_json::to_string_pretty(body).unwrap_or_default(),
        };
        Reply::tool(&text, Some(answer.into_body()), off)
    }

    /// What `initialize` tells the agent about the server as a whole.
    pub(super) fn instructions() -> &'static str {
        "The owner's LosOS box: LosOS Cloud, LosOS Repos, LosOS Mail, LosOS Chat, \
         LosOS Tag, the apps, the box's settings and the rest, one tool per field of its \
         API, acting as the person who signed these tools in. Reads always work; a tool \
         that changes something answers only when the person let their AI tools change \
         things. A destructive tool cannot be undone: ask the person first, then pass \
         confirm with the tool's name. Say which file, repository or message an answer \
         came from."
    }
}
