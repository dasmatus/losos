//! A change to the words and colour of a profile.

use alloc::format;
use alloc::string::String;

use serde_json::Value;

use super::{Accent, AccentChange, Limit, Line, Profile};

/// What to change. Absent fields stay as they are; `accent: null`
/// goes back to the colour of the name.
#[derive(Debug, Clone, Default, PartialEq, Eq, losos_fields::Fields)]
#[fields(with(pronouns, about))]
pub struct Details {
    pronouns: Option<String>,
    about: Option<String>,
    accent: AccentChange,
}

impl Details {
    /// Read a change out of a request body.
    /// # Errors
    /// The sentence saying what the body got wrong.
    pub fn parse(doc: &Value) -> Result<Details, String> {
        let Some(record) = doc.as_object() else {
            return Err(Details::shape());
        };
        let text = |key: &str| match record.get(key) {
            None | Some(Value::Null) => Ok(None),
            Some(Value::String(said)) => Ok(Some(said.clone())),
            Some(_) => Err(Details::shape()),
        };
        let accent = match record.get("accent") {
            None => AccentChange::Keep,
            Some(Value::Null) => AccentChange::OfTheName,
            Some(Value::String(said)) => match Accent::parse(said) {
                Some(accent) => AccentChange::Chosen(accent),
                None => {
                    return Err(format!(
                        "{said} is not one of the colours a profile can have"
                    ))
                }
            },
            Some(_) => return Err(Details::shape()),
        };
        Ok(Details {
            pronouns: text("pronouns")?,
            about: text("about")?,
            accent,
        })
    }

    fn shape() -> String {
        r#"body must be JSON: {"pronouns": "...", "about": "...", "accent": "teal|blue|violet|rose|amber|green" or null}, every field optional"#.into()
    }

    /// The same change, trimmed and within the limits.
    /// # Errors
    /// The sentence saying which line is too long or not one line.
    pub fn checked(&self) -> Result<Details, String> {
        let line = |said: &Option<String>, limit, what| {
            said.as_deref()
                .map(|said| Line::checked(said, limit, what))
                .transpose()
        };
        Ok(Details {
            pronouns: line(&self.pronouns, Limit::Pronouns, "pronouns")?,
            about: line(&self.about, Limit::About, "a few words about you")?,
            accent: self.accent,
        })
    }

    pub(super) fn apply(self, profile: &mut Profile) {
        if let Some(pronouns) = self.pronouns {
            profile.set_pronouns(pronouns);
        }
        if let Some(about) = self.about {
            profile.set_about(about);
        }
        match self.accent {
            AccentChange::Keep => {}
            AccentChange::OfTheName => profile.set_accent(None),
            AccentChange::Chosen(accent) => profile.set_accent(Some(accent)),
        }
    }
}
