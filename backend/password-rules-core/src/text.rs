//! Text as the language writes it.

use alloc::{format, string::String};
use core::fmt::Write as _;

/// Writes a text between quotes so that it reads back the same.
pub(crate) struct Quoted;

impl Quoted {
    pub(crate) fn text(plain: &str) -> String {
        let mut out = String::from("\"");
        for letter in plain.chars() {
            match letter {
                '"' => out.push_str("\\\""),
                '\\' => out.push_str("\\\\"),
                letter if letter.is_control() => {
                    // A String takes every write.
                    let _ = write!(out, "\\u{:04x}", u32::from(letter));
                }
                letter => out.push(letter),
            }
        }
        out.push('"');
        out
    }

    /// A list of texts.
    pub(crate) fn list(words: &[String]) -> String {
        let quoted: alloc::vec::Vec<String> = words.iter().map(|word| Self::text(word)).collect();
        format!("[{}]", quoted.join(", "))
    }
}
