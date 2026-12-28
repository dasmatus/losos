//! The labelled lines of an answer: `Name:`, `Summary:` and `File:`.

use alloc::string::{String, ToString};

use losos_widget::is_file_name;

use super::Kind;

/// Reads `label: value` lines.
pub(crate) struct Label;

impl Label {
    /// The value of a labelled line, `Summary: …` or `**Name:** …`.
    pub(crate) fn value(text: &str, label: &str) -> Option<String> {
        text.lines().find_map(|line| {
            let line = line.trim().trim_start_matches(['*', '#', '-', ' ']);
            let rest = line.strip_prefix(label)?;
            let rest = rest.strip_prefix(':')?;
            let rest = rest.trim().trim_start_matches('*').trim();
            Some(rest.trim_matches('`').trim().to_string()).filter(|value| !value.is_empty())
        })
    }

    /// A file name named on the line before a fence: `File: style.css`.
    pub(crate) fn file_before(before: &str) -> Option<String> {
        let line = before.trim_end().lines().last()?;
        let name = Self::value(line, "File")?;
        let name = name.trim_matches(['`', '*', '"']).trim().to_string();
        (is_file_name(&name) || name == Kind::App.source_file()).then_some(name)
    }

    /// The value of `name="…"` in an opening tag.
    pub(crate) fn attribute<'tag>(tag: &'tag str, name: &str) -> Option<&'tag str> {
        let at = tag.find(&alloc::format!("{name}="))? + name.len() + 1;
        let value = &tag[at..];
        let quote = value
            .chars()
            .next()
            .filter(|mark| *mark == '"' || *mark == '\'')?;
        let value = &value[1..];
        Some(value[..value.find(quote)?].trim())
    }
}
