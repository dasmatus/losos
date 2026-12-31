//! `POST /api/apps/compose`: the body an app is sent in, checked.

use super::{sent_files::SentFiles, AppKind, Conflict, Invalid, Record};
use crate::compose::AppSource;
use alloc::{
    format,
    string::{String, ToString},
};
use serde_json::Value;

/// `POST /api/apps/compose`.
#[derive(Debug, Clone, PartialEq, losos_fields::Fields)]
#[fields(get)]
pub struct ComposeRequest {
    release: String,
    title: Option<String>,
    source: AppSource,
    /// The revision the writer started from, when they say so.
    revision: Option<String>,
}

impl ComposeRequest {
    /// Read and check the body.
    ///
    /// # Errors
    /// The first thing in it the box does not take, in a sentence.
    pub fn parse(body: &Value) -> Result<Self, Invalid> {
        let release = body
            .get("release")
            .and_then(Value::as_str)
            .map_or_default(str::trim)
            .to_string();
        Record::check_release(&release)?;
        Ok(Self {
            release,
            title: Self::title_of(body.get("title"))?,
            source: Self::source_of(body)?,
            revision: Self::revision_of(body),
        })
    }

    /// The Compose file of a body and the files beside it. A Store service's
    /// comes the same way.
    ///
    /// # Errors
    /// The first thing in it the box does not take, in a sentence.
    pub fn source_of(body: &Value) -> Result<AppSource, Invalid> {
        Ok(AppSource::new(
            Self::compose_of(body.get("compose"))?,
            SentFiles::read(body.get("files"))?,
        ))
    }

    /// The revision a body says its writer started from.
    #[must_use]
    pub fn revision_of(body: &Value) -> Option<String> {
        let named = body.get("revision").and_then(Value::as_str);
        named.filter(|word| !word.is_empty()).map(str::to_string)
    }

    /// The app this one would replace among `records`, if there is one.
    ///
    /// # Errors
    /// The name belongs to an app that was not installed this way.
    pub fn replaces<'a>(&self, records: &'a [Record]) -> Result<Option<&'a Record>, Conflict> {
        let old = Record::of(records, &self.release);
        if old.is_some_and(|old| old.kind() != AppKind::Compose) {
            return Err(Conflict::new(format!(
                "Another app is already called {}. Choose a different name.",
                self.release
            )));
        }
        Ok(old)
    }

    fn title_of(sent: Option<&Value>) -> Result<Option<String>, Invalid> {
        match sent {
            None | Some(Value::Null) => Ok(None),
            Some(Value::String(title)) if title.trim().is_empty() => Ok(None),
            Some(Value::String(title))
                if title.chars().count() <= 80 && !title.contains(['\n', '\0']) =>
            {
                Ok(Some(title.trim().to_string()))
            }
            Some(_) => Err(Invalid::new(
                "The title must be one line of at most 80 characters.".into(),
            )),
        }
    }

    /// The compose file, at most 256 KiB as text. A map is kept as JSON.
    fn compose_of(sent: Option<&Value>) -> Result<String, Invalid> {
        let why = match sent {
            Some(Value::String(text)) if text.trim().is_empty() => "The compose file is empty.",
            Some(Value::String(text)) if text.len() > 256 * 1024 => {
                "The compose file is too large."
            }
            Some(Value::String(text)) if text.contains('\0') => {
                "The compose file has a NUL byte in it."
            }
            Some(Value::String(text)) => return Ok(text.clone()),
            Some(map @ Value::Object(_)) => return Ok(map.to_string()),
            _ => "Send the compose file as text.",
        };
        Err(Invalid::new(why.into()))
    }
}

#[cfg(test)]
mod tests;
