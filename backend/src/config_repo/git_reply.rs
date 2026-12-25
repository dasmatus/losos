//! Reads LosOS Repos's GraphQL answer back into a status and a body, the
//! shape [`super::Answer::read`] and every caller judge.

use serde_json::{json, Value};

/// One answer: 200 and what the field holds, or the refusal's status and
/// `{"message": "..."}`.
pub(crate) struct GitReply;

impl GitReply {
    /// What `field` answered in `body`, which came with HTTP `status`.
    pub(crate) fn read(field: &str, status: u16, body: &str) -> (u16, String) {
        let went_well = (200..300).contains(&status);
        let mut answer: Value = serde_json::from_str(body).unwrap_or_default();
        if let Some(refused) = answer.pointer("/errors/0") {
            let own = refused
                .pointer("/extensions/status")
                .and_then(Value::as_u64);
            let own = own.and_then(|own| u16::try_from(own).ok());
            // An error with no status is the server's own: the schema and
            // the answer or the request do not fit together.
            let status = if went_well {
                own.unwrap_or(500)
            } else {
                status
            };
            return (status, json!({ "message": refused["message"] }).to_string());
        }
        if !went_well {
            return (status, body.to_string());
        }
        match answer.pointer_mut(&format!("/data/{field}")) {
            Some(held) => (200, held.take().to_string()),
            None => (
                502,
                json!({ "message": "LosOS Repos answered something else" }).to_string(),
            ),
        }
    }
}

#[cfg(test)]
mod tests;
