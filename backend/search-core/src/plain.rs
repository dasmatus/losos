//! Bytes as text: which files are text at all, and how much of one is kept.

use super::limits::ReadLimit;
use alloc::string::String;

/// The text of a file.
pub struct PlainText;

impl PlainText {
    /// A text file's bytes as text; a NUL byte says it is none.
    #[must_use]
    pub fn of(bytes: &[u8]) -> Option<String> {
        if bytes.contains(&0) {
            return None;
        }
        Some(String::from_utf8_lossy(bytes).into_owned())
    }

    /// Whether a file of unknown kind starts like UTF-8 text; `head` is its
    /// first [`ReadLimit::Sniff`] bytes, or all of them.
    #[must_use]
    pub fn starts_like_text(head: &[u8]) -> bool {
        if head.contains(&0) {
            return false;
        }
        match core::str::from_utf8(head) {
            Ok(_) => true,
            // A multi-byte character cut at the end of the window is fine.
            Err(e) => e.error_len().is_none() && head.len() == ReadLimit::Sniff as usize,
        }
    }

    /// The part of a file's text worth keeping, if there is any.
    #[must_use]
    pub fn kept(text: String) -> Option<String> {
        let text = Self::clip(text);
        (!text.trim().is_empty()).then_some(text)
    }

    /// Cut to [`ReadLimit::Text`] bytes on a character boundary.
    fn clip(mut text: String) -> String {
        if text.len() > ReadLimit::Text as usize {
            let mut at = ReadLimit::Text as usize;
            while !text.is_char_boundary(at) {
                at -= 1;
            }
            text.truncate(at);
        }
        text
    }
}

#[cfg(test)]
mod tests;
