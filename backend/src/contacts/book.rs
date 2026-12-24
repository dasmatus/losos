//! The matches of a person's address books, asked of LosOS Cloud's GraphQL
//! API: the field `contactMatches` (`backend/graphql-cloud/contacts.graphql`).

use crate::cloud::contacts::{Matches, Want};
use crate::losos::Losos;
use crate::pins::CloudRequest;
use serde::Deserialize;
use serde_json::{json, Value};

/// A person's address books in LosOS Cloud.
pub struct Book;

/// What the endpoint answers: the field, or why there is none.
#[derive(Deserialize)]
struct Answered {
    data: Option<Field>,
    #[serde(default)]
    errors: Vec<Value>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Field {
    contact_matches: Matches,
}

impl Book {
    /// The book's matches for `query`, from LosOS Cloud as `login`. An empty
    /// book when LosOS Cloud does not answer: the people on the box are
    /// still offered.
    pub fn matches(losos: &mut impl Losos, login: &str, query: &str, want: Want) -> Matches {
        let word = match want {
            Want::Any => "any",
            Want::Email => "email",
            Want::Matrix => "matrix",
            Want::Mesh => "mesh",
            Want::Box => return Matches::default(),
        };
        let request = CloudRequest::ContactMatches {
            user: login,
            query,
            want: word,
        };
        match losos.cloud_request(&request) {
            Ok((200, body)) => Book::read(&body),
            Ok((status, _)) => {
                tracing::warn!(status, "LosOS Cloud refused the contact matches");
                Matches::default()
            }
            Err(e) => {
                tracing::warn!(error = %e, "could not reach LosOS Cloud for contacts");
                Matches::default()
            }
        }
    }

    /// The body of the GraphQL request.
    pub(crate) fn ask(query: &str, want: &str) -> String {
        let document = "query ($q: String!, $want: String) { \
            contactMatches(q: $q, want: $want) { knownMatrixIds matches { \
            rank key source name picture emails matrixId meshAddress contactId } } }";
        json!({ "query": document, "variables": { "q": query, "want": want } }).to_string()
    }

    /// The matches an answer holds. A refused field comes with status 200.
    fn read(body: &[u8]) -> Matches {
        match serde_json::from_slice(body) {
            Ok(Answered {
                data: Some(field), ..
            }) => field.contact_matches,
            Ok(Answered { errors, .. }) => {
                let refused = Value::Array(errors);
                tracing::warn!(%refused, "LosOS Cloud refused the contact matches");
                Matches::default()
            }
            Err(e) => {
                tracing::warn!(error = %e, "LosOS Cloud's contact matches did not read");
                Matches::default()
            }
        }
    }
}

#[cfg(test)]
mod tests;
