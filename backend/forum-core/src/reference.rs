//! What a topic is the conversation of: a live channel, or a blog post.

use alloc::{format, string::String};

/// The references that tie a topic to something else.
pub struct Reference;

impl Reference {
    /// The one topic a channel keeps its messages in.
    #[must_use]
    pub fn channel(slug: &str) -> String {
        format!("channel:{slug}")
    }

    /// The Forum reference of a blog post's comments.
    #[must_use]
    pub fn article(name: &str, slug: &str) -> String {
        format!("blog:{name}/{slug}")
    }

    /// Whether a topic with this reference is a channel's.
    #[must_use]
    pub fn is_channel(reference: Option<&str>) -> bool {
        reference.is_some_and(|text| text.starts_with("channel:"))
    }
}

#[cfg(test)]
mod tests;
