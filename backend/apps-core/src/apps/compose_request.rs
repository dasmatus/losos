//! `POST /api/apps/compose`: the body an app is sent in, checked.

use super::{sent_files::SentFiles, AppKind, Conflict, Invalid, Record};
use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};
use serde_json::Value;

/// `POST /api/apps/compose`.
#[derive(Debug, Clone, PartialEq)]
pub struct ComposeRequest {
    pub release: String,
    pub title: Option<String>,
    /// The compose file as written, YAML or JSON.
    pub compose: String,
    /// The files beside it, by path relative to it.
    pub files: Vec<(String, String)>,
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
            title: Self::title(body.get("title"))?,
            compose: Self::compose(body.get("compose"))?,
            files: SentFiles::read(body.get("files"))?,
        })
    }

    /// The app this one would replace among `records`, if there is one.
    ///
    /// # Errors
    /// The name belongs to an app that was not installed this way.
    pub fn replaces<'a>(&self, records: &'a [Record]) -> Result<Option<&'a Record>, Conflict> {
        let old = Record::of(records, &self.release);
        if old.is_some_and(|old| old.kind != AppKind::Compose) {
            return Err(Conflict(format!(
                "Another app is already called {}. Choose a different name.",
                self.release
            )));
        }
        Ok(old)
    }

    fn title(sent: Option<&Value>) -> Result<Option<String>, Invalid> {
        match sent {
            None | Some(Value::Null) => Ok(None),
            Some(Value::String(title)) if title.trim().is_empty() => Ok(None),
            Some(Value::String(title))
                if title.chars().count() <= 80 && !title.contains(['\n', '\0']) =>
            {
                Ok(Some(title.trim().to_string()))
            }
            Some(_) => Err(Invalid(
                "The title must be one line of at most 80 characters.".into(),
            )),
        }
    }

    /// The compose file, at most 256 KiB as text. A map is kept as JSON.
    fn compose(sent: Option<&Value>) -> Result<String, Invalid> {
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
        Err(Invalid(why.into()))
    }
}

#[cfg(test)]
mod tests;
