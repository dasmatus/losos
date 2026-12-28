//! Files on a message: the ones it came with and the ones a person adds.

use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};
use core::fmt;

use base64::{engine::general_purpose::STANDARD, Engine as _};
use serde::Serialize;
use serde_json::Value;

use crate::fields::Fields;
use crate::{Id, Limit, Refused, Response};

/// A file attached to a message.
#[derive(Debug, Clone, PartialEq, Serialize, losos_fields::Fields)]
#[fields(get)]
#[serde(rename_all = "camelCase")]
pub struct Attachment {
    blob_id: String,
    name: String,
    #[serde(rename = "type")]
    kind: String,
    size: u64,
}

impl Attachment {
    pub(crate) fn read(part: &Value) -> Option<Attachment> {
        let fields = Fields::new(part);
        Some(Attachment {
            blob_id: fields.text("blobId")?.to_string(),
            name: fields
                .text("name")
                .filter(|s| !s.is_empty())
                .unwrap_or("attachment")
                .to_string(),
            kind: fields
                .text("type")
                .unwrap_or("application/octet-stream")
                .to_string(),
            size: fields.number("size").unwrap_or(0),
        })
    }
}

/// A file the person attached: from their computer, or from LosOS Cloud,
/// which the page read with their own session before sending.
#[derive(Clone, PartialEq, Default, losos_fields::Fields)]
#[fields(get, build)]
pub struct Upload {
    name: String,
    kind: String,
    data: Vec<u8>,
}

impl fmt::Debug for Upload {
    // The bytes are the person's; a log line names the file and its size.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Upload")
            .field("name", &self.name)
            .field("kind", &self.kind)
            .field("bytes", &self.data.len())
            .finish()
    }
}

impl Upload {
    /// `attachments`: `[{"name", "type", "data": base64}]`.
    pub(crate) fn list(doc: &Value) -> Result<Vec<Upload>, Refused> {
        let Some(list) = doc.get("attachments").filter(|list| !list.is_null()) else {
            return Ok(Vec::new());
        };
        let Some(list) = list.as_array() else {
            return Err(Refused::new(400, "attachments is a list"));
        };
        let most = Limit::Attachments.value();
        if list.len() > most {
            return Err(Refused::new(
                400,
                format!("one message carries at most {most} files"),
            ));
        }
        let mut total = 0usize;
        let mut files = Vec::with_capacity(list.len());
        for item in list {
            let fields = Fields::new(item);
            let data = fields.text("data").and_then(|d| STANDARD.decode(d).ok());
            let Some(data) = data else {
                return Err(Refused::new(400, "an attachment's data is not base64"));
            };
            total += data.len();
            if total > Limit::AttachmentBytes.value() {
                return Err(Refused::new(
                    413,
                    "the attachments come to more than 20 MiB",
                ));
            }
            files.push(Upload {
                name: Upload::clean_name(fields.text("name").unwrap_or("")),
                kind: Upload::clean_type(fields.text("type").unwrap_or("")),
                data,
            });
        }
        Ok(files)
    }

    /// A file name that cannot break a header or name a path: no control
    /// characters, quotes, slashes or backslashes, at most 200 characters.
    #[must_use]
    pub fn clean_name(name: &str) -> String {
        let name: String = name
            .chars()
            .filter(|c| !c.is_control() && !matches!(c, '"' | '\\' | '/'))
            .take(200)
            .collect();
        let name = name.trim();
        if name.is_empty() || name == "." || name == ".." {
            "attachment".to_string()
        } else {
            name.to_string()
        }
    }

    /// A media type as a header may carry it, else
    /// `application/octet-stream`.
    #[must_use]
    pub fn clean_type(kind: &str) -> String {
        let token = |s: &str| {
            !s.is_empty()
                && s.len() <= 100
                && s.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"!#$&-^_.+".contains(&b))
        };
        let kind = kind
            .split(';')
            .next()
            .unwrap_or("")
            .trim()
            .to_ascii_lowercase();
        match kind.split_once('/') {
            Some((a, b)) if token(a) && token(b) => kind,
            _ => "application/octet-stream".to_string(),
        }
    }

    /// This file as the message points at it, once the server holds it.
    /// # Errors
    /// When the server refused the upload.
    pub fn attached(&self, resp: &Response) -> Result<Attachment, Refused> {
        let uploaded = Uploaded::read(resp)?;
        let blob_id = Id::check(uploaded.blob()?)?.as_str().to_string();
        Ok(Attachment {
            blob_id,
            name: self.name.clone(),
            kind: self.kind.clone(),
            size: Fields::new(&uploaded.0)
                .number("size")
                .unwrap_or(self.data.len() as u64),
        })
    }
}

/// What the server answered an upload with.
pub struct Uploaded(Value);

impl Uploaded {
    /// # Errors
    /// When the server refused the upload.
    pub fn read(resp: &Response) -> Result<Uploaded, Refused> {
        if !(200..300).contains(&resp.status()) {
            tracing::warn!(status = resp.status(), "the mail server refused an upload");
            return Err(Refused::odd("upload"));
        }
        resp.json("upload JSON").map(Uploaded)
    }

    /// The blob a call points at.
    /// # Errors
    /// When the answer names none.
    pub fn blob(&self) -> Result<&str, Refused> {
        Fields::new(&self.0)
            .text("blobId")
            .ok_or_else(|| Refused::odd("upload blobId"))
    }
}
