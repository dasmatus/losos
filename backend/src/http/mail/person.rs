//! Whose mailbox a call reads, and what a refusal says.

use crate::http::reply::Reply;
use crate::http::Api;
use actix_web::http::StatusCode;
use actix_web::HttpResponse;
use losos_admission_core::principal::Principal;

/// Whose mailbox a call reads, and what a refusal says.
pub(in crate::http) struct MailPerson;

impl MailPerson {
    pub(in crate::http) fn mail_refused(refused: &crate::mail::Refused) -> HttpResponse {
        Reply::err(
            StatusCode::from_u16(refused.status()).unwrap_or(StatusCode::BAD_GATEWAY),
            refused.message(),
        )
    }

    /// The person a mail call is made as, or the answer for a caller who is
    /// nobody's mailbox: the spare key, an edge, or a person LosOS Login is
    /// holding to their own account.
    pub(in crate::http) fn mail_person<'a>(
        api: &Api,
        who: &'a Principal,
    ) -> Result<&'a crate::people::Person, Box<HttpResponse>> {
        if api.mail.open().is_none() {
            return Err(Box::new(Reply::err(
                StatusCode::NOT_FOUND,
                "there is no mail on this box",
            )));
        }
        match who.person() {
            Some(p) if p.groups().iter().any(|g| g == crate::people::LOCKED) => Err(Box::new(
                HttpResponse::Forbidden().json(serde_json::json!({
                    "error": "finish what LosOS Login asks of your account first",
                    "locked": true,
                })),
            )),
            Some(p) => Ok(p),
            None => Err(Box::new(Reply::err(
                StatusCode::CONFLICT,
                "the spare key has no mailbox; sign in with LosOS Login to read mail",
            ))),
        }
    }

    /// The answer for a message a moderator holds (`crate::moderation`): it
    /// neither opens nor moves until they let it go. Deleting it is the
    /// person's own choice and stays open.
    pub(in crate::http) fn not_held<'a>(
        api: &Api,
        person: &'a crate::people::Person,
        id: &str,
    ) -> Result<&'a crate::people::Person, Box<HttpResponse>> {
        if api.moderation.is_held(person.name(), id) {
            return Err(Box::new(HttpResponse::Forbidden().json(
                serde_json::json!({
                    "error": "a moderator is holding this message",
                    "held": true,
                }),
            )));
        }
        Ok(person)
    }
}
