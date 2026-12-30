//! What any program printed.

use alloc::string::{String, ToString};

/// Reads it.
#[derive(Debug, Clone, Copy)]
pub struct Output;

impl Output {
    /// The first line that says something, for a one-line reason.
    #[must_use]
    pub fn first_line(bytes: &[u8]) -> String {
        String::from_utf8_lossy(bytes)
            .lines()
            .map(str::trim)
            .find(|line| !line.is_empty())
            .unwrap_or("")
            .to_string()
    }

    /// All of it as text, without the space around it.
    #[must_use]
    pub fn text(bytes: &[u8]) -> String {
        String::from_utf8_lossy(bytes).trim().to_string()
    }
}
