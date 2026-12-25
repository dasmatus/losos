//! An image a stack needs on the box before its services start.

use alloc::{
    format,
    string::{String, ToString},
};
use serde_json::Value;

/// The image, and how the app wants it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Image {
    pub name: String,
    pub platform: Option<String>,
    /// Fetched again although the box has it (`pull_policy: always`).
    pub fresh: bool,
}

impl Image {
    /// The image of a shaped service.
    pub(super) fn of(shaped: &Value) -> Self {
        let text = |key: &str| shaped[key].as_str().map(str::to_string);
        let pull = text("pull_policy").unwrap_or_default();
        Self {
            name: text("image").unwrap_or_default(),
            platform: text("platform"),
            fresh: matches!(pull.as_str(), "always" | "daily" | "weekly")
                || pull.starts_with("every_"),
        }
    }

    /// Its line in `images.txt`, which `losos-stack` reads.
    #[must_use]
    pub fn line(&self) -> String {
        let platform = self.platform.as_deref().unwrap_or("-");
        let pull = if self.fresh { "fresh" } else { "missing" };
        format!("{} {platform} {pull}", self.name)
    }
}
