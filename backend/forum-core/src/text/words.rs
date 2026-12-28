use super::Slug;
use crate::{
    error::{Error, Result},
    limits::Limit,
};
use alloc::{
    format,
    string::{String, ToString},
};

/// A category an administrator adds, checked and trimmed.
#[derive(Debug, PartialEq, Eq, losos_fields::Fields)]
#[fields(get(name, description))]
pub struct NewCategory<'a> {
    slug: &'a str,
    name: String,
    description: &'a str,
    kind: &'a str,
}

impl<'a> NewCategory<'a> {
    /// # Errors
    /// When a part of it is not one a category can have; the error says why.
    pub fn check(
        slug: &'a str,
        name: &str,
        description: &'a str,
        kind: &'a str,
    ) -> Result<NewCategory<'a>> {
        if !Slug::is_ok(slug) {
            return Err(Error::Invalid(
                "a short name is lowercase letters, digits and dashes".into(),
            ));
        }
        if !matches!(kind, "topics" | "channel") {
            return Err(Error::Invalid(
                "a category holds topics or is a channel".into(),
            ));
        }
        let name = Words::title(name)?;
        let description = description.trim();
        if description.chars().count() > 500 {
            return Err(Error::Invalid(
                "a description is at most 500 characters".into(),
            ));
        }
        Ok(NewCategory {
            slug,
            name,
            description,
            kind,
        })
    }
}

/// The checks on what a person writes. Each gives the text back as it is
/// kept.
pub struct Words;

impl Words {
    /// # Errors
    /// When the title is empty, too long or more than one line.
    pub fn title(title: &str) -> Result<String> {
        let title = title.trim();
        if title.is_empty() {
            return Err(Error::Invalid("a title is needed".into()));
        }
        let most = Limit::Title.size();
        if title.chars().count() > most {
            return Err(Error::Invalid(format!(
                "a title is at most {most} characters"
            )));
        }
        if title.chars().any(char::is_control) {
            return Err(Error::Invalid("a title is one line".into()));
        }
        Ok(title.to_string())
    }

    /// # Errors
    /// When the text is empty or over `max` bytes.
    pub fn body(body: &str, max: usize) -> Result<&str> {
        let body = body.trim();
        if body.is_empty() {
            return Err(Error::Invalid("the text is empty".into()));
        }
        if body.len() > max {
            return Err(Error::Invalid(format!("the text is over {max} bytes")));
        }
        Ok(body)
    }

    /// A blog post's summary, which may be empty and may have lines.
    /// # Errors
    /// When it is too long or holds control characters.
    pub fn summary(summary: &str) -> Result<&str> {
        let summary = summary.trim();
        if summary.chars().count() > 500
            || summary
                .chars()
                .any(|letter| letter.is_control() && letter != '\n')
        {
            return Err(Error::Invalid("a summary is at most 500 characters".into()));
        }
        Ok(summary)
    }

    /// What a conversation is under (`blog:<name>/<slug>`).
    /// # Errors
    /// When it is empty, too long or more than one line.
    pub fn reference(reference: &str) -> Result<()> {
        if reference.is_empty() || reference.len() > 300 || reference.chars().any(char::is_control)
        {
            return Err(Error::Invalid(
                "ref is one line of at most 300 bytes".into(),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
