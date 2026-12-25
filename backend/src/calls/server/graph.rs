//! `/calls/api/graphql` (`calls.graphql`): starting a call, saying no to one
//! and inviting a guest, for the person nginx names.

use super::super::admit::{Refusal, UserId};
use super::super::person::remote_user;
use super::State;
use crate::graph_http::Endpoint;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};
use losos_graph::{Answer, BadSchema, Call, Carried, Carrier, Payload, Schema};
use serde::de::DeserializeOwned;
use serde_json::{json, Value};

/// A signed-in person asking the SFU for something.
#[derive(Clone)]
pub struct Caller {
    pub(super) state: State,
    pub(super) user: UserId,
}

/// A field that gets no value, as its caller reads why.
pub(super) struct Refused(Answer);

impl From<Answer> for Refused {
    fn from(answer: Answer) -> Refused {
        Refused(answer)
    }
}

impl From<Refusal> for Refused {
    fn from(refusal: Refusal) -> Refused {
        Refused(Answer {
            status: refusal.status(),
            body: json!({ "error": refusal.code() }),
        })
    }
}

impl Caller {
    /// The schema, for [`State::graph`].
    /// # Errors
    /// When `calls.graphql` is no schema.
    pub fn schema() -> Result<Schema, BadSchema> {
        Schema::parse(include_str!("../calls.graphql"))
    }

    /// POST and GET `/calls/api/graphql`.
    pub(super) async fn serve(
        state: web::Data<State>,
        req: HttpRequest,
        body: web::Bytes,
    ) -> HttpResponse {
        let state = State::clone(&state);
        let user = match state.resolve.resolve(remote_user(&req)) {
            Ok(user) => user,
            Err(refusal) => {
                return Endpoint::refusal(StatusCode::UNAUTHORIZED, refusal.code());
            }
        };
        let asked = match Endpoint::asked(&req, &body) {
            Ok(asked) => asked,
            Err(why) => return Endpoint::refused(why),
        };
        let schema = state.graph.clone();
        Endpoint::answer(&schema, asked, Box::new(Caller { state, user })).await
    }

    /// The SFU's loop is gone, or it dropped the question.
    pub(super) fn stopping() -> Answer {
        Answer {
            status: 503,
            body: json!({ "error": "calls are stopping" }),
        }
    }

    fn input<T: DeserializeOwned>(payload: Payload) -> Result<T, Answer> {
        let input = match payload {
            Payload::Json(input) => input,
            Payload::None | Payload::Text(_) => Value::Null,
        };
        serde_json::from_value(input).map_err(|wrong| Answer {
            status: 400,
            body: json!({ "error": wrong.to_string() }),
        })
    }

    async fn answer(&self, call: Call) -> Result<Value, Refused> {
        match (call.method.as_str(), call.pattern.as_str()) {
            ("GET", "/calls/api/calls") => Ok(json!({ "ready": true })),
            ("POST", "/calls/api/calls") => self.start(Self::input(call.payload)?).await,
            ("POST", "/calls/api/decline") => self.decline(Self::input(call.payload)?).await,
            ("POST", "/calls/api/invites") => self.invite(Self::input(call.payload)?).await,
            _ => Err(Refused(Answer {
                status: 404,
                body: Value::Null,
            })),
        }
    }
}

impl Carrier for Caller {
    fn carry(&self, call: Call) -> Carried {
        let caller = self.clone();
        Box::pin(async move {
            let body = caller.answer(call).await;
            body.map_or_else(|refused| refused.0, |body| Answer { status: 200, body })
        })
    }
}

#[cfg(test)]
mod tests;
