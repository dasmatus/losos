//! The files people send with an issue: how large, under what name, and
//! which of them a page may show.

use crate::access::Refusal;
use crate::wiki::Picture;
use alloc::string::String;

pub struct SentFile;

impl SentFile {
    /// The largest one, in bytes: what LosOS Chat takes too.
    #[must_use]
    pub fn most_bytes() -> usize {
        100 * 1024 * 1024
    }

    /// The name it is kept under: the last part of what the browser said,
    /// on one line and at most 200 characters long.
    ///
    /// # Errors
    /// That nothing is left of it.
    pub fn name(said: &str) -> Result<String, Refusal> {
        let last = said.rsplit(['/', '\\']).next().unwrap_or_default();
        let name: String = last
            .chars()
            .filter(|letter| !letter.is_control())
            .take(200)
            .collect();
        match name.trim() {
            "" | "." | ".." => Err(Refusal::bad("The file needs a name.")),
            name => Ok(name.into()),
        }
    }

    /// The content type of a picture or a recording. Any other file is only
    /// ever saved, so nothing sent here runs on the box's origin.
    #[must_use]
    pub fn shown_as(name: &str) -> Option<&'static str> {
        let ext = name.rsplit_once('.')?.1.to_ascii_lowercase();
        Some(match ext.as_str() {
            "ogg" | "oga" | "opus" => "audio/ogg",
            "webm" | "weba" => "audio/webm",
            "m4a" => "audio/mp4",
            "mp3" => "audio/mpeg",
            "wav" => "audio/wav",
            _ => return Picture::content_type(name),
        })
    }
}

#[cfg(test)]
mod tests;
