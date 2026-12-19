//! `/cloud/api/office/pdf/{id}`: a LosOS Office document as a PDF. losos-mdx
//! writes it with each footnote in place (`render_paged`), `page.rs` adds
//! the page setup and sheet, `pictures.rs` the pictures, and `WeasyPrint`
//! (`print.rs`, `modules/office-pdf.nix`) lays it out: each note at the
//! foot of the page that cites it, the contents with page numbers.

mod page;
mod pictures;
mod print;
mod routes;

use crate::office::actix::Sessions;
use crate::office::store::StoreError;
use actix_web::http::StatusCode;
use actix_web::HttpResponse;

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

impl Pdf {
    /// Document `id` of `login` as a PDF from the maker at `socket`, its
    /// text from `text` (the page's) or the file, its pictures from the file.
    ///
    /// # Errors
    /// [`PdfError`], naming why there is none.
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
            let text = String::from_utf8(bytes)
                .map_err(|_| PdfError::Unreadable("not UTF-8".to_string()))?;
            (text, Vec::new())
        };
        let flavour = losos_mdx::Flavour::for_name(&info.name).unwrap_or(losos_mdx::Flavour::Mdx);
        let document = text.unwrap_or(document);
        let parsed = flavour
            .parse(&document)
            .map_err(|e| PdfError::Unreadable(e.to_string()))?;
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
        let html = page::Page {
            rendered: &rendered,
            stem: &stem,
        }
        .html(&mut read);
        let socket = socket.ok_or(PdfError::Unavailable)?;
        let bytes = print::Maker { socket }.pdf(html.as_bytes())?;
        Ok(Pdf {
            name: format!("{stem}.pdf"),
            bytes,
        })
    }
}
