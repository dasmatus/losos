//! A message as a file, and its attachments.

use crate::http::guard::Guard;
use crate::http::mail::person::MailPerson;
use crate::http::Api;
use actix_web::{web, HttpRequest, HttpResponse};
use losos_wire_core::field::Field;

/// A message as a file, and its attachments.
pub(in crate::http) struct MailFiles;

impl MailFiles {
    /// `GET /api/mail/messages/{id}/raw`: the whole message, for the page to
    /// decrypt or check a signature on. Never shown as a document.
    pub(in crate::http) async fn get_mail_raw(
        api: web::Data<Api>,
        req: HttpRequest,
        path: web::Path<String>,
    ) -> HttpResponse {
        Guard::guarded_as(&api, &req, "/api/mail/messages/raw", false, |who| {
            match MailPerson::mail_person(&api, who).map(|p| api.mail.raw(p, &path)) {
                Ok(Ok(bytes)) => HttpResponse::Ok()
                    .content_type("application/octet-stream")
                    .insert_header((
                        "Content-Disposition",
                        "attachment; filename=\"message.eml\"",
                    ))
                    .insert_header(("X-Content-Type-Options", "nosniff"))
                    .insert_header(("Cache-Control", "private, no-store"))
                    .body(bytes),
                Ok(Err(r)) => MailPerson::mail_refused(&r),
                Err(resp) => *resp,
            }
        })
        .await
    }

    /// `GET /api/mail/attachments/{blob}?name=<file name>`: an attachment, as
    /// a download. Never shown inline: a file from a stranger is not opened
    /// under this origin.
    pub(in crate::http) async fn get_mail_attachment(
        api: web::Data<Api>,
        req: HttpRequest,
        path: web::Path<String>,
    ) -> HttpResponse {
        Guard::guarded_as(&api, &req, "/api/mail/attachments", false, |who| {
            let name = web::Query::<std::collections::HashMap<String, String>>::from_query(
                req.query_string(),
            )
            .ok()
            .and_then(|q| q.get("name").cloned())
            .unwrap_or_else(|| "attachment".into());
            // Only what cannot break the header or the file system.
            let name: String = name
                .chars()
                .filter(|c| !c.is_control() && !matches!(c, '"' | '\\' | '/'))
                .take(120)
                .collect();
            let name = if name.trim().is_empty() {
                "attachment".to_string()
            } else {
                name
            };
            match MailPerson::mail_person(&api, who).map(|p| api.mail.download(p, &path)) {
                Ok(Ok((_, bytes))) => HttpResponse::Ok()
                    .content_type("application/octet-stream")
                    .insert_header((
                        "Content-Disposition",
                        format!(
                            "attachment; filename=\"{}\"; filename*=UTF-8''{}",
                            name.replace(|c: char| !c.is_ascii(), "_"),
                            Field::percent(&name)
                        ),
                    ))
                    .insert_header(("X-Content-Type-Options", "nosniff"))
                    .insert_header(("Cache-Control", "private, no-store"))
                    .body(bytes),
                Ok(Err(r)) => MailPerson::mail_refused(&r),
                Err(resp) => *resp,
            }
        })
        .await
    }
}
