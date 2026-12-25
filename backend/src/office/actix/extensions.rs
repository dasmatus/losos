//! The file types the editor opens.

use super::super::refusal::Refusal;
use super::{person, Sessions};
use actix_web::HttpRequest;
use actix_web::HttpResponse;

/// The file types the editor opens.
pub struct Extensions;

impl Extensions {
    pub(crate) fn extensions_handler(req: &HttpRequest, sessions: &Sessions) -> HttpResponse {
        if person(req).is_none() {
            return Refusal::signed_out();
        }
        Self::extensions_answer(sessions)
    }

    #[must_use]
    pub fn extensions_answer(sessions: &Sessions) -> HttpResponse {
        let list: Vec<_> = sessions.capabilities.list();
        HttpResponse::Ok().json(serde_json::json!({ "extensions": list }))
    }
}
