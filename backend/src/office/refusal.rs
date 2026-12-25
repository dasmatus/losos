//! What a refused call tells the page: `error`, a sentence or a word, and
//! `code`, the word to act on.

use super::import::{CreateError, ImportError};
use super::StoreError;
use actix_web::error::BlockingError;
use actix_web::http::StatusCode;
use actix_web::HttpResponse;
use serde_json::{json, Value};

/// The refusals the Office routes share.
pub(crate) struct Refusal;

impl Refusal {
    /// A refusal that is one word.
    pub(crate) fn named(status: StatusCode, word: &str) -> HttpResponse {
        HttpResponse::build(status).json(json!({ "error": word, "code": word }))
    }

    pub(crate) fn not_found() -> HttpResponse {
        Refusal::named(StatusCode::NOT_FOUND, "notFound")
    }

    /// The store failed, or the work on it broke off.
    pub(crate) fn broken() -> HttpResponse {
        Refusal::named(StatusCode::INTERNAL_SERVER_ERROR, "store")
    }

    /// The answer of an import step that ran on the blocking pool.
    pub(crate) fn or_json(ran: Result<Result<Value, CreateError>, BlockingError>) -> HttpResponse {
        match ran {
            Ok(Ok(answer)) => HttpResponse::Ok().json(answer),
            Ok(Err(refused)) => refused.refusal(),
            Err(_) => Refusal::broken(),
        }
    }

    /// Nobody is named as the person asking.
    pub(crate) fn signed_out() -> HttpResponse {
        crate::cloud::api::error(StatusCode::UNAUTHORIZED, "signIn", "sign in to open Office")
    }

    /// A type LosOS Office does not open. It is named apart, so the page can
    /// say it in the person's language.
    pub(crate) fn unsupported(extension: &str) -> HttpResponse {
        HttpResponse::UnprocessableEntity().json(json!({
            "error": "unsupported",
            "code": "unsupported",
            "extension": extension,
        }))
    }
}

impl ImportError {
    fn status(&self) -> StatusCode {
        match self {
            ImportError::PackageTooLarge
            | ImportError::TooManyEntries
            | ImportError::PartTooLarge(_)
            | ImportError::MediaTooLarge(_)
            | ImportError::MediaTotalTooLarge
            | ImportError::ExpandsTooFar
            | ImportError::SuspiciousRatio(_)
            | ImportError::HtmlTooLarge
            | ImportError::BodyTooLarge => StatusCode::PAYLOAD_TOO_LARGE,
            ImportError::Unsupported(_) => StatusCode::UNPROCESSABLE_ENTITY,
            ImportError::InvalidMediaName(_)
            | ImportError::InvalidMedia(_)
            | ImportError::EmptyBody
            | ImportError::RawMarkup
            | ImportError::LossyNotice
            | ImportError::BadPackage(_)
            | ImportError::BadPart(_)
            | ImportError::MissingPart(_) => StatusCode::BAD_REQUEST,
        }
    }

    /// The JSON body. An unsupported format is named apart from the
    /// sentence, so the page can say it in the person's language.
    pub(crate) fn answer(&self) -> Value {
        let error = self.to_string();
        match (self, self.status()) {
            (ImportError::Unsupported(extension), _) => {
                json!({ "error": error, "code": "unsupported", "extension": extension })
            }
            (_, StatusCode::PAYLOAD_TOO_LARGE) => json!({ "error": error, "code": "tooLarge" }),
            _ => json!({ "error": error, "code": "badFile" }),
        }
    }

    pub(crate) fn refusal(&self) -> HttpResponse {
        HttpResponse::build(self.status()).json(self.answer())
    }
}

impl CreateError {
    pub(crate) fn refusal(&self) -> HttpResponse {
        match self {
            CreateError::Import(refused) => refused.refusal(),
            CreateError::Store(StoreError::NotFound | StoreError::Forbidden) => {
                Refusal::not_found()
            }
            CreateError::Store(StoreError::Exists) => {
                Refusal::named(StatusCode::CONFLICT, "exists")
            }
            CreateError::Store(StoreError::InvalidName) => {
                Refusal::named(StatusCode::BAD_REQUEST, "invalidName")
            }
            CreateError::Store(error) => {
                tracing::warn!(%error, "office import create failed");
                Refusal::broken()
            }
            CreateError::Archive(error) => {
                tracing::warn!(%error, "office import pack failed");
                Refusal::named(StatusCode::BAD_REQUEST, "invalidName")
            }
        }
    }
}

#[cfg(test)]
mod tests;
