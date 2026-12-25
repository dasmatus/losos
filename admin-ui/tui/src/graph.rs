//! One question to a box's GraphQL API at `/api/graphql`: a document that
//! asks for one root field, its variables, and the field's answer as the
//! rest of this client reads one.

use serde_json::{json, Value};
use url::form_urlencoded::Serializer;

use crate::envelope::{Answer, Call};
use crate::problem::{Problem, Result};
use crate::tr;

mod ask;
pub use ask::Ask;

/// Where a box answers GraphQL.
enum Endpoint {
    Box,
}

impl Endpoint {
    fn path(&self) -> &'static str {
        match self {
            Endpoint::Box => "/api/graphql",
        }
    }
}

/// A document with its variables, and for a destructive field the name of
/// the tool the person agreed to.
#[derive(Debug, Clone, PartialEq, losos_fields::Fields)]
#[fields(get, with(confirm))]
pub struct Question {
    document: String,
    variables: Value,
    confirm: Option<String>,
}

impl Question {
    /// `document` with `variables`, an object or null for none.
    #[must_use]
    pub fn new(document: impl Into<String>, variables: Value) -> Question {
        Question {
            document: document.into(),
            variables,
            confirm: None,
        }
    }

    /// Whether the document only reads: its first word is not `mutation`.
    #[must_use]
    pub fn reads(&self) -> bool {
        !self.document.trim_start().starts_with("mutation")
    }

    /// The call as a POST, for a carrier whose token is not held to reading.
    #[must_use]
    pub fn posted(&self) -> Call {
        let mut body = json!({ "query": self.document });
        if !self.variables.is_null() {
            body["variables"] = self.variables.clone();
        }
        Call::build()
            .method("POST".into())
            .path(Endpoint::Box.path().into())
            .body(body)
            .raw(false)
            .confirm(self.confirm.clone())
            .done()
    }

    /// The call as a GET when it only reads: a read-only access token makes
    /// no other.
    #[must_use]
    pub fn fetched(&self) -> Call {
        if !self.reads() {
            return self.posted();
        }
        let mut pairs = Serializer::new(String::new());
        pairs.append_pair("query", &self.document);
        if !self.variables.is_null() {
            pairs.append_pair("variables", &self.variables.to_string());
        }
        // The box refuses a path with `..` anywhere in it.
        let pairs = pairs.finish().replace("..", "%2E%2E");
        Call::build()
            .method("GET".into())
            .path(format!("{}?{pairs}", Endpoint::Box.path()))
            .body(Value::Null)
            .raw(false)
            .confirm(self.confirm.clone())
            .done()
    }

    /// What the one root field answered: its value, or its refusal with the
    /// status, the sentence and the flags the route gave.
    /// # Errors
    /// When the box has no GraphQL API yet.
    pub fn answered(answer: Answer) -> Result<Answer> {
        let (status, mut body, sealed) = answer.into_parts();
        if let Some(refusal) = body
            .get_mut("errors")
            .and_then(|errors| errors.get_mut(0))
            .map(Value::take)
        {
            return Ok(Answer::refused(refusal, status, sealed));
        }
        let field = body
            .get_mut("data")
            .and_then(Value::as_object_mut)
            .and_then(|data| data.values_mut().next())
            .map(Value::take);
        match field {
            Some(value) => Ok(Answer::build()
                .status(status)
                .body(value)
                .sealed(sealed)
                .done()),
            None if status == 404 => Err(Problem::new("losos::box", tr!("tui.graph.tooOld"))),
            None => Ok(Answer::build()
                .status(status)
                .body(body)
                .sealed(sealed)
                .done()),
        }
    }
}

impl Answer {
    /// The answer a GraphQL error stands for.
    fn refused(mut error: Value, status: u16, sealed: bool) -> Answer {
        let mut body = match error.get_mut("extensions").map(Value::take) {
            Some(Value::Object(flags)) => flags,
            _ => serde_json::Map::new(),
        };
        let own = body.remove("status").and_then(|code| code.as_u64());
        let own = own.and_then(|code| u16::try_from(code).ok());
        body.insert(
            "error".into(),
            error.get_mut("message").map_or(Value::Null, Value::take),
        );
        Answer::build()
            // An error without a status is the API's own: the question is wrong.
            .status(own.unwrap_or(if status < 400 { 400 } else { status }))
            .body(Value::Object(body))
            .sealed(sealed)
            .done()
    }
}

#[cfg(test)]
mod tests;
