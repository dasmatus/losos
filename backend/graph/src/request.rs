//! A GraphQL request as it arrives over HTTP, and what is refused before
//! any field runs.

use async_graphql::parser::types::OperationType;
use async_graphql::{Request, Variables};
use serde::Deserialize;
use serde_json::Value;

use crate::bulk::Bulk;

/// The request: `{"query", "variables"?, "operationName"?}`, or the same
/// three in the query string of a GET.
#[derive(Debug, Clone, Default, Deserialize, losos_fields::Fields)]
#[fields(get(query), with(query), build)]
#[serde(rename_all = "camelCase")]
pub struct Asked {
    query: String,
    #[serde(default)]
    variables: Value,
    #[serde(default)]
    operation_name: Option<String>,
}

/// Why a request is refused as a whole.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum Refused {
    #[error(r#"the body is {{"query", "variables"?, "operationName"?}}"#)]
    Shape,
    #[error("a GET only reads: send a mutation with POST")]
    Writes,
    #[error("send the request as application/json")]
    NotJson,
}

impl Refused {
    /// The HTTP status that says so.
    #[must_use]
    pub fn status(self) -> u16 {
        match self {
            Refused::Shape => 400,
            Refused::Writes => 405,
            Refused::NotJson => 415,
        }
    }
}

impl Asked {
    /// The request a POST's JSON body holds. Any other type is refused: a
    /// form on another site can send it along with the visitor's cookie.
    /// # Errors
    /// When it is not JSON, or no request.
    pub fn from_post(content_type: Option<&str>, body: &[u8]) -> Result<Asked, Refused> {
        let essence = content_type.and_then(|full| full.split(';').next());
        if !essence.is_some_and(|kind| kind.trim().eq_ignore_ascii_case("application/json")) {
            return Err(Refused::NotJson);
        }
        serde_json::from_slice(body).map_err(|_| Refused::Shape)
    }

    /// The request the pairs of a GET's query string hold.
    /// # Errors
    /// When they hold none, or `variables` is not JSON.
    pub fn from_pairs(pairs: impl IntoIterator<Item = (String, String)>) -> Result<Asked, Refused> {
        let mut asked = Asked::default();
        for (name, value) in pairs {
            match name.as_str() {
                "query" => asked.query = value,
                "operationName" => asked.operation_name = Some(value),
                "variables" => {
                    asked.variables = serde_json::from_str(&value).map_err(|_| Refused::Shape)?;
                }
                _ => {}
            }
        }
        if asked.query.is_empty() {
            return Err(Refused::Shape);
        }
        Ok(asked)
    }

    /// The same request, refused when any operation in it is not a query.
    /// One that does not parse, or is too much to, passes: running it says so.
    /// # Errors
    /// [`Refused::Writes`].
    pub fn read_only(self) -> Result<Asked, Refused> {
        let parsed = !Bulk::too_much(&self.query);
        let writes = parsed
            && async_graphql::parser::parse_query(&self.query).is_ok_and(|document| {
                document
                    .operations
                    .iter()
                    .any(|(_, operation)| operation.node.ty != OperationType::Query)
            });
        if writes {
            return Err(Refused::Writes);
        }
        Ok(self)
    }

    pub(crate) fn into_request(self) -> Request {
        let request = Request::new(self.query).variables(Variables::from_json(self.variables));
        match self.operation_name {
            Some(name) => request.operation_name(name),
            None => request,
        }
    }
}
