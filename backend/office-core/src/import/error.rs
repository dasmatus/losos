//! Why an import is refused.

use alloc::string::String;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ImportError {
    #[error("office file .{0} is not a supported import format")]
    Unsupported(String),
    #[error("office package is over the 64 MiB limit")]
    PackageTooLarge,
    #[error("consolidated HTML is over the 128 MiB limit")]
    HtmlTooLarge,
    #[error("media file {0} is over the 32 MiB limit")]
    MediaTooLarge(String),
    #[error("office package has more than 4096 entries")]
    TooManyEntries,
    #[error("office part {0} is over the 16 MiB limit")]
    PartTooLarge(String),
    #[error("the pictures in the office package are over 64 MiB together")]
    MediaTotalTooLarge,
    #[error("office package expands past 128 MiB")]
    ExpandsTooFar,
    #[error("office part {0} expands too far for its compressed size")]
    SuspiciousRatio(String),
    #[error("media file name {0} is not safe")]
    InvalidMediaName(String),
    #[error("media file {0} is not valid base64")]
    InvalidMedia(String),
    #[error("final MDX is over the 1 MiB limit")]
    BodyTooLarge,
    #[error("the converted document is empty")]
    EmptyBody,
    #[error("the converted document still contains raw Office markup")]
    RawMarkup,
    #[error("the old lossy import notice is not a converted document")]
    LossyNotice,
    #[error("office package is not a readable ZIP: {0}")]
    BadPackage(String),
    #[error("office part {0} is not valid UTF-8")]
    BadPart(String),
    #[error("office package is missing {0}")]
    MissingPart(String),
}
