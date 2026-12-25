//! The Markdown of a page, as it is shown and as it is kept.

use crate::access::Refusal;
use alloc::string::String;

/// A page's text.
pub struct PageText;

impl PageText {
    /// The most of one page the API reads or takes, in bytes.
    #[must_use]
    pub fn most_bytes() -> usize {
        1024 * 1024
    }

    /// The text of a file of `size` bytes whose first `bytes` were read.
    #[must_use]
    pub fn shown(bytes: &[u8], size: usize) -> String {
        let mut text = String::from_utf8_lossy(bytes).into_owned();
        if size > bytes.len() {
            text.push_str("\n\n…");
        }
        text
    }

    /// Whether a page may be this long.
    ///
    /// # Errors
    /// That it is too long.
    pub fn check(text: &str) -> Result<(), Refusal> {
        if text.len() > Self::most_bytes() {
            return Err(Refusal::bad("The page is longer than a megabyte."));
        }
        Ok(())
    }

    /// The text as the file holds it: Unix line ends, and one at the end.
    #[must_use]
    pub fn kept(text: &str) -> String {
        let mut text = text.replace("\r\n", "\n");
        if !text.ends_with('\n') {
            text.push('\n');
        }
        text
    }
}

#[cfg(test)]
mod tests;
