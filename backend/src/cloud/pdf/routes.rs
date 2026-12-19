//! The PDF's routes: `GET` makes it of the file as it is, `POST` of the
//! text the page sends, which may be ahead of the file.

use super::{Pdf, PdfError};
use crate::cloud::auth::Who;
use crate::cloud::Cloud;
use crate::office::actix::Sessions;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};
use std::fmt::Write as _;
use std::sync::Arc;

impl Pdf {
    /// `/cloud/api/office/pdf/{id}`, ahead of the office scope.
    pub fn resource() -> actix_web::Resource {
        web::resource("/cloud/api/office/pdf/{id}")
            .get(Self::export)
            .post(Self::export_text)
    }

    /// `GET /pdf/{id}`: the file as it is.
    pub async fn export(
        who: Who,
        path: web::Path<String>,
        cloud: web::Data<Arc<Cloud>>,
        sessions: web::Data<Sessions>,
    ) -> HttpResponse {
        Self::answer(who, path.into_inner(), &cloud, sessions, None).await
    }

    /// `POST /pdf/{id}`: the text in the body, as the page has it now.
    pub async fn export_text(
        req: HttpRequest,
        who: Who,
        path: web::Path<String>,
        body: web::Payload,
        cloud: web::Data<Arc<Cloud>>,
        sessions: web::Data<Sessions>,
    ) -> HttpResponse {
        if crate::cloud::server::cross_site(&req) {
            return crate::cloud::api::error(
                StatusCode::FORBIDDEN,
                "crossSite",
                "a request from another site",
            );
        }
        let bytes = match crate::cloud::dav::read_body(body, losos_mdx::Limit::Source.get()).await {
            Ok(bytes) => bytes,
            Err(response) => return *response,
        };
        let Ok(text) = String::from_utf8(bytes) else {
            return PdfError::Unreadable("not UTF-8".to_string()).answer();
        };
        Self::answer(who, path.into_inner(), &cloud, sessions, Some(text)).await
    }

    /// The PDF as a download, or the error as JSON.
    async fn answer(
        who: Who,
        id: String,
        cloud: &Cloud,
        sessions: web::Data<Sessions>,
        text: Option<String>,
    ) -> HttpResponse {
        let sessions = sessions.into_inner();
        let socket = cloud.config.pdf_socket.clone();
        let login = who.login.clone();
        let made =
            web::block(move || Self::make(&sessions, socket.as_deref(), (&login, &id), text)).await;
        match made {
            Ok(Ok(pdf)) => {
                let name = pdf.encoded_name();
                HttpResponse::Ok()
                    .content_type("application/pdf")
                    .insert_header(("X-Content-Type-Options", "nosniff"))
                    .insert_header(("Cache-Control", "private, no-store"))
                    .insert_header((
                        "Content-Disposition",
                        format!("attachment; filename=\"document.pdf\"; filename*=UTF-8''{name}"),
                    ))
                    .body(pdf.bytes)
            }
            Ok(Err(e)) => e.answer(),
            Err(_) => HttpResponse::InternalServerError().finish(),
        }
    }

    /// The name for `filename*=UTF-8''`: RFC 5987's attr-char as it is,
    /// every other byte as `%XX`.
    fn encoded_name(&self) -> String {
        let mut out = String::with_capacity(self.name.len());
        for byte in self.name.bytes() {
            if byte.is_ascii_alphanumeric() || b".-_".contains(&byte) {
                out.push(char::from(byte));
            } else {
                let _ = write!(out, "%{byte:02X}");
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::Pdf;

    #[test]
    fn the_name_is_encoded_for_the_header() {
        let pdf = Pdf {
            name: "Záhrada a-b_c.pdf".to_string(),
            bytes: Vec::new(),
        };
        assert_eq!(pdf.encoded_name(), "Z%C3%A1hrada%20a-b_c.pdf");
    }
}
