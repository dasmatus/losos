//! What belongs to whoever runs the server.

use alloc::{boxed::Box, string::String};

use losos_editor_core::Language;

/// Knows the languages and speaks to the person writing.
pub trait Host {
    /// Reads a text the editor opened or changed, by where it is.
    fn read(&self, uri: &str, text: String) -> Box<dyn Language>;

    /// The sentence kept under a key, with its `{name}` places filled in.
    fn says(&self, key: &str, holes: &[(&'static str, String)]) -> String;

    /// The language the editor speaks, such as `sk` or `de-AT`.
    fn speak(&mut self, locale: &str);
}
