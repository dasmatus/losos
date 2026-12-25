//! One stored picture.

use alloc::format;
use alloc::string::String;

use serde::{Deserialize, Serialize};

use super::Kind;

/// Which upload a stored picture is, and its type.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get, new)]
pub struct Stored {
    /// Never reused on the box, not even for someone who is removed and
    /// added again under the same name, so the URL of a replaced or removed
    /// picture never serves another one from a cache.
    version: u64,
    #[serde(rename = "contentType")]
    content_type: String,
}

impl Stored {
    /// Where the page reads this picture of `name`'s.
    #[must_use]
    pub fn url(&self, name: &str, kind: Kind) -> String {
        format!("/api/profiles/{name}/{}?v={}", kind.as_str(), self.version)
    }
}
