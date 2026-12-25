//! The fixed names of LosOS Tag, and the Matrix names of its assistants.

use alloc::format;
use alloc::string::{String, ToString};

/// A name the box, the pages and the chat all know.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TagName {
    /// The `owner` of the built-in assistant, and of an area an
    /// administrator grades for the whole box.
    Everyone,
    /// The person no tag's tools ever touch on disk, whoever asks.
    NotShared,
    /// The built-in assistant's slug, so `@LosOS` answers on every box.
    BuiltinSlug,
    /// The built-in assistant's display name.
    BuiltinDisplay,
    /// The plain handle people type: `@LosOS`, case as they like it.
    BuiltinHandle,
    /// The start of every assistant's Matrix localpart.
    Prefix,
}

impl TagName {
    #[must_use]
    pub fn text(self) -> &'static str {
        match self {
            TagName::Everyone => "everyone",
            TagName::NotShared => "notshared",
            TagName::BuiltinSlug => "losos-tag",
            TagName::BuiltinDisplay => "LosOS Tag",
            TagName::BuiltinHandle => "losos",
            TagName::Prefix => "tag-",
        }
    }

    /// Matrix localpart (`tag-<slug>`) for an assistant slug or an already
    /// prefixed id. Join, typing and replies must all use this same user.
    #[must_use]
    pub fn matrix_localpart(assistant: &str) -> String {
        if assistant.starts_with(TagName::Prefix.text()) {
            assistant.to_string()
        } else {
            format!("{}{assistant}", TagName::Prefix.text())
        }
    }

    /// The box's own assistant's name on Matrix.
    #[must_use]
    pub fn builtin_localpart() -> String {
        Self::matrix_localpart(TagName::BuiltinSlug.text())
    }
}

/// A Matrix user id, `@name:server`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MatrixUser<'a>(pub &'a str);

impl<'a> MatrixUser<'a> {
    /// The name in front of the first `:`, which a name itself never
    /// carries, even when a server name does.
    #[must_use]
    pub fn localpart(self) -> Option<&'a str> {
        let (name, _) = self.0.strip_prefix('@')?.split_once(':')?;
        Some(name)
    }

    /// Whether it is an assistant of LosOS Tag.
    #[must_use]
    pub fn is_assistant(self) -> bool {
        self.0
            .strip_prefix('@')
            .is_some_and(|name| name.starts_with(TagName::Prefix.text()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matrix_localpart_keeps_the_tag_prefix() {
        for assistant in ["losos-tag", "tag-losos-tag"] {
            assert_eq!(TagName::matrix_localpart(assistant), "tag-losos-tag");
        }
    }

    #[test]
    fn a_name_ends_at_the_first_colon() {
        let user = MatrixUser("@tag-gardener:box.local:8448");
        assert_eq!(user.localpart(), Some("tag-gardener"));
        assert_eq!(MatrixUser("tag-gardener:box").localpart(), None);
        assert!(MatrixUser("@tag-gardener").is_assistant());
        assert!(!MatrixUser("@eva:box.local").is_assistant());
    }
}
