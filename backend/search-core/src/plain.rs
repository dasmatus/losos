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
mod tests {
    use super::{PlainText, ReadLimit};

    #[test]
    fn text_is_clipped_on_a_character_boundary() {
        let text = PlainText::clip("ž".repeat(ReadLimit::Text as usize));
        assert!(text.len() <= ReadLimit::Text as usize);
        assert!(text.chars().all(|letter| letter == 'ž'));
    }

    #[test]
    fn only_a_cut_character_is_forgiven() {
        assert!(PlainText::starts_like_text("Café".as_bytes()));
        assert!(!PlainText::starts_like_text(b"Caf\xc3"));
        assert!(!PlainText::starts_like_text(b"a\0b"));
        let mut head = "a".repeat(ReadLimit::Sniff as usize - 1).into_bytes();
        head.push(0xc3);
        assert!(PlainText::starts_like_text(&head));
        assert_eq!(PlainText::of(b"a\0b"), None);
        assert_eq!(PlainText::kept(" \n".into()), None);
    }
}
