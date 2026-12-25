//! What a refused conversion answers.

use super::ConvertError;
use crate::office::import::CreateError;
use crate::office::refusal::Refusal;
use actix_web::http::StatusCode;
use actix_web::HttpResponse;

/// What a refused conversion answers.
pub(super) struct Refused;

impl Refused {
    /// `ConvertError` to an HTTP response.
    pub(super) fn convert_error(error: ConvertError) -> HttpResponse {
        match error {
            ConvertError::Store(error) => CreateError::Store(error).refusal(),
            ConvertError::Unsupported => Refusal::named(StatusCode::BAD_REQUEST, "unsupported"),
            ConvertError::NotUtf8 => Refusal::named(StatusCode::BAD_REQUEST, "notUtf8"),
            ConvertError::Archive(error) => {
                tracing::warn!(error=%error, "office convert pack failed");
                Refusal::broken()
            }
        }
    }
}
