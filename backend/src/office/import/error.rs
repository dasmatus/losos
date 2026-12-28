//! Why an import fails here: the core's refusal, or the store's or the
//! archive's.

use crate::office::archive::ArchiveError;
use crate::office::store::StoreError;
use losos_office_core::import::ImportError as Refused;

/// [`Refused`] as a type of this crate, which `office::refusal` gives its
/// answer to. The texts are the core's.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ImportError {
    #[error("{}", Refused::Unsupported(.0.clone()))]
    Unsupported(String),
    #[error("{}", Refused::PackageTooLarge)]
    PackageTooLarge,
    #[error("{}", Refused::HtmlTooLarge)]
    HtmlTooLarge,
    #[error("{}", Refused::MediaTooLarge(.0.clone()))]
    MediaTooLarge(String),
    #[error("{}", Refused::TooManyEntries)]
    TooManyEntries,
    #[error("{}", Refused::PartTooLarge(.0.clone()))]
    PartTooLarge(String),
    #[error("{}", Refused::MediaTotalTooLarge)]
    MediaTotalTooLarge,
    #[error("{}", Refused::ExpandsTooFar)]
    ExpandsTooFar,
    #[error("{}", Refused::SuspiciousRatio(.0.clone()))]
    SuspiciousRatio(String),
    #[error("{}", Refused::InvalidMediaName(.0.clone()))]
    InvalidMediaName(String),
    #[error("{}", Refused::InvalidMedia(.0.clone()))]
    InvalidMedia(String),
    #[error("{}", Refused::BodyTooLarge)]
    BodyTooLarge,
    #[error("{}", Refused::EmptyBody)]
    EmptyBody,
    #[error("{}", Refused::RawMarkup)]
    RawMarkup,
    #[error("{}", Refused::LossyNotice)]
    LossyNotice,
    #[error("{}", Refused::BadPackage(.0.clone()))]
    BadPackage(String),
    #[error("{}", Refused::BadPart(.0.clone()))]
    BadPart(String),
    #[error("{}", Refused::MissingPart(.0.clone()))]
    MissingPart(String),
}

impl From<Refused> for ImportError {
    fn from(refused: Refused) -> Self {
        match refused {
            Refused::Unsupported(what) => ImportError::Unsupported(what),
            Refused::PackageTooLarge => ImportError::PackageTooLarge,
            Refused::HtmlTooLarge => ImportError::HtmlTooLarge,
            Refused::MediaTooLarge(what) => ImportError::MediaTooLarge(what),
            Refused::TooManyEntries => ImportError::TooManyEntries,
            Refused::PartTooLarge(what) => ImportError::PartTooLarge(what),
            Refused::MediaTotalTooLarge => ImportError::MediaTotalTooLarge,
            Refused::ExpandsTooFar => ImportError::ExpandsTooFar,
            Refused::SuspiciousRatio(what) => ImportError::SuspiciousRatio(what),
            Refused::InvalidMediaName(what) => ImportError::InvalidMediaName(what),
            Refused::InvalidMedia(what) => ImportError::InvalidMedia(what),
            Refused::BodyTooLarge => ImportError::BodyTooLarge,
            Refused::EmptyBody => ImportError::EmptyBody,
            Refused::RawMarkup => ImportError::RawMarkup,
            Refused::LossyNotice => ImportError::LossyNotice,
            Refused::BadPackage(what) => ImportError::BadPackage(what),
            Refused::BadPart(what) => ImportError::BadPart(what),
            Refused::MissingPart(what) => ImportError::MissingPart(what),
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum CreateError {
    #[error(transparent)]
    Import(#[from] ImportError),
    #[error(transparent)]
    Store(#[from] StoreError),
    #[error(transparent)]
    Archive(#[from] ArchiveError),
}
