//! Why a packed document is refused.

use alloc::string::String;

#[derive(Debug, thiserror::Error)]
pub enum ArchiveError {
    #[error("packed document is too large")]
    TooLarge,
    #[error("too many archive members")]
    TooManyEntries,
    #[error("unsafe archive member: {0}")]
    Unsafe(String),
    #[error("unexpected archive member: {0}")]
    Unexpected(String),
    #[error("archive member is not a regular file: {0}")]
    NotRegular(String),
    #[error("missing archive member: {0}")]
    Missing(&'static str),
    #[error("bad manifest: {0}")]
    BadManifest(String),
    #[error("invalid or unknown mimetype")]
    BadMimetype,
    #[error("mimetype does not match manifest kind")]
    KindMismatch,
    #[error("document.mdx is not valid UTF-8")]
    NotUtf8,
    #[error("xz: {0}")]
    Xz(String),
    #[error("tar: {0}")]
    Tar(String),
}
