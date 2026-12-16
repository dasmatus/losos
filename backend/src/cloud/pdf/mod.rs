//! `GET /cloud/api/office/pdf/{id}`: a LosOS Office document as a PDF with
//! real pages. losos-mdx writes the document for a paged layout, each
//! footnote in place (`render_paged`); `page.rs` wraps it in the page
//! setup and the print sheet; `pictures.rs` puts its pictures inside; and
//! WeasyPrint, behind a socket of its own with no network and no files
//! (`modules/office-pdf.nix`), lays it out (`print.rs`): footnotes at the
//! foot of the page that cites them, the table of contents with page numbers.

mod page;
mod pictures;
mod print;

use crate::cloud::auth::Who;
use crate::cloud::Cloud;
use crate::office::actix::Sessions;
use crate::office::store::StoreError;
use actix_web::http::StatusCode;
use actix_web::{web, HttpRequest, HttpResponse};
use std::sync::Arc;

/// Why a document has no PDF.
#[derive(Debug, thiserror::Error)]
pub enum PdfError {
    #[error(transparent)]
    Store(#[from] StoreError),
    #[error("not a document that has pages")]
    Unsupported,
    #[error("the document does not read: {0}")]
    Unreadable(String),
    #[error("the box has no PDF maker")]
    Unavailable,
    #[error("the PDF maker failed: {0}")]
    Failed(String),
}

impl PdfError {
    fn answer(&self) -> HttpResponse {
        let (status, code) = match self {
            PdfError::Store(StoreError::NotFound | StoreError::Forbidden) => {
                (StatusCode::NOT_FOUND, "notFound")
            }
            PdfError::Store(_) => (StatusCode::INTERNAL_SERVER_ERROR, "store"),
            PdfError::Unsupported => (StatusCode::BAD_REQUEST, "unsupported"),
            PdfError::Unreadable(_) => (StatusCode::UNPROCESSABLE_ENTITY, "unreadable"),
            PdfError::Unavailable => (StatusCode::SERVICE_UNAVAILABLE, "pdfUnavailable"),
            PdfError::Failed(_) => (StatusCode::BAD_GATEWAY, "pdfFailed"),
        };
        if status.is_server_error() {
            tracing::warn!(error = %self, "office pdf");
        }
        crate::cloud::api::error(status, code, &self.to_string())
    }
}

/// A finished PDF and the name it downloads as.
pub struct Pdf {
    pub name: String,
    pub bytes: Vec<u8>,
}

/// The document `id` of `login` as a PDF, made by the maker at `socket`:
/// its text as `text` gives it (the page's, which may be ahead of the
/// file), else as the file holds it. Pictures come from the file.
pub fn make(
    sessions: &Sessions,
    socket: Option<&std::path::Path>,
    (login, id): (&str, &str),
    text: Option<String>,
) -> Result<Pdf, PdfError> {
    let store = sessions.store.as_ref();
    let info = store.stat(login, id)?;
    let ext = crate::office::extension(&info.name).unwrap_or_default();
    let packed = crate::office::archive::is_packed(&info.name);
    if !matches!(
        ext.as_str(),
        "paper" | "paperx" | "tmplt" | "tmpltx" | "md" | "markdown" | "note"
    ) {
        return Err(PdfError::Unsupported);
    }
    let bytes = store.read(login, id)?;
    let (document, media) = if packed {
        let package = crate::office::archive::unpack(&bytes)
            .map_err(|e| PdfError::Unreadable(e.to_string()))?;
        (package.document, package.media)
    } else {
        let text =
            String::from_utf8(bytes).map_err(|_| PdfError::Unreadable("not UTF-8".to_string()))?;
        (text, Vec::new())
    };
    let flavour = losos_mdx::Flavour::for_name(&info.name).unwrap_or(losos_mdx::Flavour::Mdx);
    let document = text.unwrap_or(document);
    let parsed =
        losos_mdx::parse(&document, flavour).map_err(|e| PdfError::Unreadable(e.to_string()))?;
    let rendered = parsed.render_paged(&losos_mdx::Plain);
    let stem = info
        .name
        .rsplit_once('.')
        .map_or(info.name.as_str(), |(s, _)| s)
        .to_string();
    let mut read = |name: &str| -> Option<Vec<u8>> {
        if packed {
            let bare = name.trim_start_matches("./").trim_start_matches("media/");
            media
                .iter()
                .find(|(n, _)| n == bare)
                .map(|(_, d)| d.clone())
        } else {
            store.read_beside(login, id, name).ok()
        }
    };
    let html = page::document(&rendered, &stem, &mut read);
    let bytes = print::pdf(socket.ok_or(PdfError::Unavailable)?, html.as_bytes())?;
    Ok(Pdf {
        name: format!("{stem}.pdf"),
        bytes,
    })
}

/// `GET /pdf/{id}`: the file as it is.
pub async fn export(
    who: Who,
    path: web::Path<String>,
    cloud: web::Data<Arc<Cloud>>,
    sessions: web::Data<Sessions>,
) -> HttpResponse {
    answer(who, path.into_inner(), &cloud, sessions, None).await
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
    let bytes = match crate::cloud::dav::read_body(body, losos_mdx::MAX_SOURCE).await {
        Ok(bytes) => bytes,
        Err(response) => return response,
    };
    let Ok(text) = String::from_utf8(bytes) else {
        return PdfError::Unreadable("not UTF-8".to_string()).answer();
    };
    answer(who, path.into_inner(), &cloud, sessions, Some(text)).await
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
    let made = web::block(move || make(&sessions, socket.as_deref(), (&login, &id), text)).await;
    match made {
        Ok(Ok(pdf)) => {
            let name = percent_encoding::utf8_percent_encode(
                &pdf.name,
                percent_encoding::NON_ALPHANUMERIC,
            );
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
