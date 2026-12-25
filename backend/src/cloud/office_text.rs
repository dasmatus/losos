//! `GET /cloud/api/office/template/{id}`: the text of a LosOS Office
//! template (`.tmplt`, or `.tmpltx` unpacked), for a document whose front
//! matter names it with `template:`. The editor reads only the template's
//! front matter from it. Any other file answers 404, so the route cannot
//! read arbitrary files out of a packed document or anywhere else.

use crate::cloud::auth::Who;
use crate::office::actix::Sessions;
use crate::office::archive;
use crate::office::store::StoreError;
use actix_web::{web, HttpResponse, Scope};
use losos_office_core::file_name::FileName;

/// The route's handler and the checks it makes.
pub struct TemplateText;

/// What the store gave back for a template id.
enum Found {
    Text(String),
    NotTemplate,
}

impl TemplateText {
    /// `scope` (the office scope, `office::scope`) with this route in it.
    pub fn route(scope: Scope) -> Scope {
        scope.route("/template/{id}", web::get().to(Self::get))
    }

    /// The template's text, or `NotTemplate` for any other file or a
    /// packed file that does not unpack.
    fn text(sessions: &Sessions, login: &str, id: &str) -> Result<Found, StoreError> {
        let info = sessions.store().stat(login, id)?;
        if !FileName::is_template(info.name()) {
            return Ok(Found::NotTemplate);
        }
        let bytes = sessions.store().read(login, id)?;
        let text = if archive::is_packed(info.name()) {
            match archive::unpack(&bytes) {
                Ok(package) => package.into_document(),
                Err(_) => return Ok(Found::NotTemplate),
            }
        } else {
            match String::from_utf8(bytes) {
                Ok(text) => text,
                Err(_) => return Ok(Found::NotTemplate),
            }
        };
        Ok(Found::Text(text))
    }

    /// `GET /template/{id}`.
    pub async fn get(
        who: Who,
        id: web::Path<String>,
        sessions: web::Data<Sessions>,
    ) -> HttpResponse {
        let id = id.into_inner();
        let sessions = sessions.into_inner();
        let login = who.login().clone();
        let result = web::block(move || Self::text(&sessions, &login, &id)).await;
        match result {
            Ok(Ok(Found::Text(text))) => HttpResponse::Ok()
                .content_type("text/plain; charset=utf-8")
                .insert_header(("X-Content-Type-Options", "nosniff"))
                .insert_header(("Cache-Control", "private, max-age=0, must-revalidate"))
                .body(text),
            Ok(Ok(Found::NotTemplate) | Err(StoreError::NotFound | StoreError::Forbidden)) => {
                HttpResponse::NotFound().json(serde_json::json!({"error":"notFound"}))
            }
            Ok(Err(e)) => {
                tracing::warn!(error=%e, "office template read failed");
                HttpResponse::InternalServerError().json(serde_json::json!({"error":"store"}))
            }
            Err(_) => HttpResponse::InternalServerError().finish(),
        }
    }
}

#[cfg(test)]
mod tests;
