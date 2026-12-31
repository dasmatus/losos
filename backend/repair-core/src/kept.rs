//! Why a service is kept from OpenCode.

use alloc::string::String;

use serde_json::{json, Value};

/// The reason, with the image it is about.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Kept {
    /// The Compose file cannot be read as services with images.
    #[error("the Compose file does not name an image for every service")]
    NoImages,
    /// An image made on this box or brought as a file.
    #[error("the image {0} is on this box only")]
    Local(String),
    /// A registry that is not on the list of public ones.
    #[error("the image {0} comes from a registry that is not known to be public")]
    PrivateRegistry(String),
    /// The registry asked for an account, or does not know the image.
    #[error("the image {0} cannot be read without signing in")]
    NeedsAccount(String),
    /// The registry did not answer, so nothing is proven.
    #[error("the registry of {0} did not answer, so it is not proven public")]
    Unproven(String),
}

impl Kept {
    /// The word the pages translate.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::NoImages => "noImages",
            Self::Local(_) => "localImage",
            Self::PrivateRegistry(_) => "privateRegistry",
            Self::NeedsAccount(_) => "needsAccount",
            Self::Unproven(_) => "unproven",
        }
    }

    #[must_use]
    pub fn image(&self) -> Option<&str> {
        match self {
            Self::NoImages => None,
            Self::Local(image)
            | Self::PrivateRegistry(image)
            | Self::NeedsAccount(image)
            | Self::Unproven(image) => Some(image),
        }
    }

    /// Whether asking again later may prove the image public.
    #[must_use]
    pub fn may_pass(&self) -> bool {
        matches!(self, Self::Unproven(_))
    }

    #[must_use]
    pub fn view(&self) -> Value {
        json!({ "code": self.code(), "image": self.image() })
    }
}
