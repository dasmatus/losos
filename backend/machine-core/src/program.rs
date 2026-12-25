//! The programs of the image, with their words apart and never a shell.

use alloc::string::{String, ToString};
use alloc::vec::Vec;

/// The user QEMU and everything that reads the guest's image runs as. The
/// daemon's firewall knows it by this number (`modules/docker/fence.nix`).
#[derive(Debug, Clone, Copy)]
#[repr(u32)]
pub enum User {
    Guest = 8006,
}

/// One program and its words.
#[derive(Debug, Clone, PartialEq, Eq, losos_fields::Fields)]
#[fields(get, edit(words))]
pub struct Program {
    name: &'static str,
    words: Vec<String>,
}

impl Program {
    #[must_use]
    pub fn new(name: &'static str, words: &[&str]) -> Self {
        Self {
            name,
            words: words.iter().map(ToString::to_string).collect(),
        }
    }

    /// Add one more word.
    #[must_use]
    pub fn word(mut self, word: impl Into<String>) -> Self {
        self.words.push(word.into());
        self
    }
}
