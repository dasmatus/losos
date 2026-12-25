use super::{json, Error, Forum, Person, StatusCode, Value};
use losos_graph::Answer;

/// Who sent a request, taken from it before it leaves the request's thread.
#[derive(losos_fields::Fields)]
#[fields(get(who), new)]
pub(super) struct Caller {
    who: Option<Person>,
    /// The browser says another site sent it.
    cross_site: bool,
}

impl Caller {
    /// Who may write now: the same person and gate rules as a form.
    pub(super) fn writer(&self, forum: &Forum) -> Result<&Person, Refusal> {
        if self.cross_site {
            return Err(Refusal::CrossSite);
        }
        let who = self.signed_in()?;
        let gate = forum.gate();
        if !gate.open() {
            return Err(Refusal::Closed(gate.reason().clone()));
        }
        Ok(who)
    }

    pub(super) fn signed_in(&self) -> Result<&Person, Refusal> {
        self.who.as_ref().ok_or(Refusal::SignIn)
    }
}

/// Why a field has no answer.
pub(super) enum Refusal {
    CrossSite,
    SignIn,
    /// The box's connection does not allow writing, and why.
    Closed(Option<String>),
    Store(Error),
}

pub(super) type Reply = Result<Value, Refusal>;

impl From<Error> for Refusal {
    fn from(error: Error) -> Refusal {
        Refusal::Store(error)
    }
}

impl Refusal {
    fn status(&self) -> StatusCode {
        match self {
            Refusal::SignIn => StatusCode::UNAUTHORIZED,
            Refusal::CrossSite | Refusal::Store(Error::Forbidden) => StatusCode::FORBIDDEN,
            Refusal::Closed(_) => StatusCode::CONFLICT,
            Refusal::Store(Error::Invalid(_)) => StatusCode::BAD_REQUEST,
            Refusal::Store(Error::NotFound) => StatusCode::NOT_FOUND,
            Refusal::Store(Error::Store(_)) => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }
}

impl From<Refusal> for Answer {
    fn from(refusal: Refusal) -> Answer {
        let status = refusal.status().as_u16();
        let body = match refusal {
            Refusal::CrossSite => json!({ "error": "crossSite" }),
            Refusal::SignIn => json!({ "error": "signIn" }),
            Refusal::Closed(reason) => json!({
                "error": "the box's connection does not allow writing",
                "reason": reason,
            }),
            Refusal::Store(error) => json!({ "error": error.to_string() }),
        };
        Answer::new(status, body)
    }
}
