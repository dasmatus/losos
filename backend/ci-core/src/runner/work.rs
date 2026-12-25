//! A job as the daemon hands it to the runner, the image it runs in and
//! the pieces its log goes back in.

use crate::edge::Base64;
use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::time::Duration;
use serde_json::Value;

/// The answer to a claim.
#[derive(Debug, Clone, losos_fields::Fields)]
#[fields(get(kind, id, origin, name, payload, archive), copy(timeout))]
pub struct Work {
    kind: String,
    id: String,
    origin: String,
    name: String,
    payload: Value,
    timeout: Duration,
    /// The commit's files and the run's artifacts, a gzipped tar.
    archive: Vec<u8>,
}

impl Work {
    /// # Errors
    /// When the archive is not base64.
    pub fn read(answer: &Value) -> Result<Work, base64::DecodeError> {
        let text = |key: &str| answer[key].as_str().unwrap_or("").to_string();
        let seconds = answer["timeoutSecs"].as_u64().unwrap_or(3600).max(60);
        Ok(Work {
            kind: text("kind"),
            id: text("id"),
            origin: text("origin"),
            name: text("name"),
            payload: answer["payload"].clone(),
            timeout: Duration::from_secs(seconds),
            archive: Base64::decode(&text("archive"))?,
        })
    }

    /// The name of the job's folder.
    #[must_use]
    pub fn folder(&self) -> String {
        format!("{}-{}", self.kind, self.id.replace(['/', '.'], "_"))
    }
}

/// The images a box runs jobs in.
#[derive(Clone, Copy, losos_fields::Fields)]
#[fields(new)]
pub struct Images<'a> {
    /// `runs-on` label to image.
    by_label: &'a BTreeMap<String, String>,
    /// For a job whose labels name none.
    default: &'a str,
}

impl Images<'_> {
    /// The image for a job: its `container:`, else the first `runs-on`
    /// label the box has an image for, else the default.
    #[must_use]
    pub fn of(&self, payload: &Value) -> String {
        let container = match &payload["container"] {
            Value::String(image) => Some(image.as_str()),
            Value::Object(container) => container.get("image").and_then(Value::as_str),
            _ => None,
        };
        if let Some(image) = container.filter(|image| !image.is_empty()) {
            return image.to_string();
        }
        payload["runsOn"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .find_map(|label| self.by_label.get(&label.to_ascii_lowercase()))
            .map_or_else(|| self.default.to_string(), Clone::clone)
    }
}

/// The log's next piece for the daemon.
pub struct Chunk;

impl Chunk {
    /// The most of a log one report carries; the edge takes 512 KiB.
    #[must_use]
    pub fn largest() -> usize {
        256 * 1024
    }

    /// Up to that many bytes off the front of `log`, on a character
    /// boundary.
    pub fn take(log: &mut String) -> String {
        if log.len() <= Self::largest() {
            return core::mem::take(log);
        }
        let mut cut = Self::largest();
        while !log.is_char_boundary(cut) {
            cut -= 1;
        }
        let rest = log.split_off(cut);
        core::mem::replace(log, rest)
    }
}

#[cfg(test)]
mod tests;
