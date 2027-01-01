//! The secrets of a project's file. What it prints is known to everyone, so
//! the box puts its own in every place the same one stands.

use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use crate::secret::Secret;

/// Each secret of the file, and the one it becomes.
pub(crate) struct Made<'d> {
    draw: &'d mut dyn FnMut(usize) -> String,
    known: Vec<(String, String)>,
}

/// How long a secret the box makes is.
#[derive(Debug, Clone, Copy)]
enum SecretChars {
    Usual = 32,
    Most = 128,
}

impl<'d> Made<'d> {
    pub(crate) fn new(draw: &'d mut dyn FnMut(usize) -> String) -> Self {
        Self {
            draw,
            known: Vec::new(),
        }
    }

    /// Whether a setting called `name` holds a secret a service makes up, as
    /// against one that only has to do with signing in.
    pub(crate) fn is_for(name: &str) -> bool {
        let name = name.to_ascii_uppercase();
        let last = name.rsplit('_').next().unwrap_or_default();
        let is_last = matches!(
            last,
            "PASSWORD" | "PASS" | "PASSWD" | "PWD" | "SECRET" | "TOKEN" | "KEY" | "SALT" | "PEPPER"
        );
        is_last || (name.contains("SECRET") && last != "FILE") || name.ends_with("PASSWORD")
    }

    /// Use the owner's own `value` wherever the file has `shown`.
    pub(crate) fn keep(&mut self, shown: &str, value: &str) {
        if !shown.is_empty() && !self.known.iter().any(|(one, _)| one == shown) {
            self.known.push((shown.to_owned(), value.to_owned()));
        }
    }

    /// The secret in place of `shown`, at least as long.
    pub(crate) fn of(&mut self, shown: &str) -> String {
        if let Some((_, value)) = self
            .known
            .iter()
            .find(|(one, value)| one == shown || value == shown)
        {
            return value.clone();
        }
        let chars = shown.chars().count();
        let value =
            (self.draw)(chars.clamp(SecretChars::Usual as usize, SecretChars::Most as usize));
        self.known.push((shown.to_owned(), value.clone()));
        value
    }

    /// `text` with the secrets inside an address or a `name=value` changed.
    pub(crate) fn inside(&self, text: &str) -> String {
        let mut text = text.to_owned();
        for (shown, value) in &self.known {
            text = text.replace(&format!(":{shown}@"), &format!(":{value}@"));
            for pair in ["password=", "pass=", "pwd="] {
                text = text.replace(&format!("{pair}{shown}"), &format!("{pair}{value}"));
            }
        }
        text
    }

    /// `text` with a placeholder for each secret made here or the owner's.
    pub(crate) fn veiled(&self, text: &str) -> String {
        let mut text = text.to_owned();
        for (_, value) in self.known.iter().filter(|(_, value)| value.len() > 7) {
            text = text.replace(value.as_str(), "<made>");
        }
        text
    }

    /// Whether the name says more than [`Self::is_for`]: anything private.
    pub(crate) fn is_private(name: &str) -> bool {
        Secret::named(name).is_likely()
    }
}
