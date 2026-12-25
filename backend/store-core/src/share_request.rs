//! `POST /api/store/share`, read from its document.

use alloc::string::String;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{values::Values, Invalid, Text};

/// How a config travels. Mirrors the UI's `StoreShareMode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ShareMode {
    #[serde(alias = "git")]
    Repos,
    Link,
}

/// `POST /api/store/share`, parsed and validated.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(item_id, repo_url, expires_at), copy(mode), build)]
pub struct ShareRequest {
    item_id: String,
    mode: ShareMode,
    repo_url: Option<String>,
    expires_at: Option<String>,
}

impl ShareRequest {
    /// `read_time` turns an ISO-8601 time into the form the store keeps, or
    /// nothing when it is not one.
    ///
    /// # Errors
    /// With [`Invalid`] when a field is missing or wrong.
    pub fn parse(doc: &Value, read_time: fn(&str) -> Option<String>) -> Result<Self, Invalid> {
        let item_id = Text::id_field(doc, "itemId")?;
        let mode = match Text::field(doc, "mode").as_deref() {
            Some("git" | "repos") => ShareMode::Repos,
            Some("link") => ShareMode::Link,
            _ => return Err(Invalid::new("mode must be repos or link".into())),
        };
        Self::check_values(doc, mode)?;
        let repo_url = Self::repo_url_of(doc, mode)?;
        let expires_at = match doc.get("expiresAt") {
            None | Some(Value::Null) => None,
            Some(Value::String(raw)) => Some(
                read_time(raw.trim())
                    .ok_or_else(|| Invalid::new("expiresAt must be an ISO-8601 time".into()))?,
            ),
            Some(_) => {
                return Err(Invalid::new(
                    "expiresAt must be an ISO-8601 time or null".into(),
                ))
            }
        };
        Ok(Self {
            item_id,
            mode,
            repo_url,
            expires_at,
        })
    }

    /// A signed link carries its content in the URL: values assigned to it
    /// would travel with the link, so they are refused rather than silently
    /// dropped. The UI makes the same promise.
    fn check_values(doc: &Value, mode: ShareMode) -> Result<(), Invalid> {
        let Some(values) = doc.get("values").filter(|values| !values.is_null()) else {
            return Ok(());
        };
        if mode == ShareMode::Link && values.as_object().is_some_and(|map| !map.is_empty()) {
            return Err(Invalid::new(
                "a signed link cannot carry values; use mode repos for private values".into(),
            ));
        }
        Values::check(values).map(drop)
    }

    fn repo_url_of(doc: &Value, mode: ShareMode) -> Result<Option<String>, Invalid> {
        let repo_url = match Text::field(doc, "repoUrl") {
            Some(raw) => Some(Text::repo_url(&raw)?),
            None => None,
        };
        match (mode, &repo_url) {
            (ShareMode::Repos, None) => Err(Invalid::new("mode repos needs repoUrl".into())),
            (ShareMode::Link, Some(_)) => Err(Invalid::new("mode link takes no repoUrl".into())),
            _ => Ok(repo_url),
        }
    }
}
