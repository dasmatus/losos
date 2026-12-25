//! The settings file (`env_file`) an app ships for a service.

use alloc::{
    string::{String, ToString},
    vec::Vec,
};

/// A file of `KEY=value` lines. Swarm holds the values themselves, so the
/// box reads the file once and no copy of it reaches a container.
pub struct EnvFile;

impl EnvFile {
    /// Every setting in `text`: comments, blank lines and a key with no
    /// value are left out, and one pair of quotes around a value is dropped.
    #[must_use]
    pub fn parse(text: &str) -> Vec<(String, String)> {
        text.lines().filter_map(Self::line).collect()
    }

    fn line(line: &str) -> Option<(String, String)> {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            return None;
        }
        let line = line.strip_prefix("export ").unwrap_or(line);
        let (key, value) = line.split_once('=')?;
        let key = key.trim();
        (!key.is_empty()).then(|| (key.to_string(), Self::unquoted(value.trim()).to_string()))
    }

    fn unquoted(value: &str) -> &str {
        ['"', '\'']
            .into_iter()
            .find_map(|quote| value.strip_prefix(quote)?.strip_suffix(quote))
            .unwrap_or(value)
    }
}

#[cfg(test)]
mod tests;
