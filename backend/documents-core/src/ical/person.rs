//! The people an event names.

use super::line::Line;
use super::text::Text;
use alloc::borrow::ToOwned;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

/// Someone an event names: its organizer or an attendee.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, losos_fields::Fields)]
#[fields(get, set(email, status), with(email, name, matrix))]
#[serde(default, rename_all = "camelCase")]
pub struct Person {
    email: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    name: String,
    /// `NEEDS-ACTION`, `ACCEPTED`, `DECLINED`, `TENTATIVE`, `DELEGATED`.
    #[serde(skip_serializing_if = "String::is_empty")]
    status: String,
    /// Their Matrix ID, when the page knew it (`X-LOSOS-MATRIX`), for a
    /// chat or a call with them.
    #[serde(skip_serializing_if = "String::is_empty")]
    matrix: String,
}

impl Person {
    pub(super) fn from_line(line: &Line) -> Option<Person> {
        let value = line.value().trim();
        let email = value
            .strip_prefix("mailto:")
            .or_else(|| value.strip_prefix("MAILTO:"))
            .unwrap_or(value);
        if email.is_empty() || !email.contains('@') {
            return None;
        }
        Some(Person {
            email: Text::bounded(email, 254).to_ascii_lowercase(),
            name: Text::bounded(line.param("CN").unwrap_or(""), 200),
            status: line
                .param("PARTSTAT")
                .unwrap_or("")
                .to_ascii_uppercase()
                .chars()
                .take(20)
                .collect(),
            matrix: Text::bounded(line.param("X-LOSOS-MATRIX").unwrap_or(""), 255),
        })
    }

    /// The `ORGANIZER` or `ATTENDEE` line for them.
    pub(super) fn line(&self, name: &str, attendee: bool) -> String {
        let mut line = Line::build()
            .name(name.to_owned())
            .params(Vec::new())
            .value(format!("mailto:{}", self.email))
            .done();
        if !self.name.is_empty() {
            line.params_mut().push(("CN".into(), self.name.clone()));
        }
        if attendee {
            line.params_mut()
                .push(("ROLE".into(), "REQ-PARTICIPANT".into()));
            let status = if self.status.is_empty() {
                "NEEDS-ACTION"
            } else {
                &self.status
            };
            line.params_mut()
                .push(("PARTSTAT".into(), status.to_owned()));
            if status == "NEEDS-ACTION" {
                line.params_mut().push(("RSVP".into(), "TRUE".into()));
            }
        }
        if !self.matrix.is_empty() {
            line.params_mut()
                .push(("X-LOSOS-MATRIX".into(), self.matrix.clone()));
        }
        line.text()
    }

    /// The person as the page sent them, tidied, with no answer yet.
    pub(super) fn cleaned(&self) -> Result<Person, String> {
        let email = self.email.trim().to_ascii_lowercase();
        let breaks = |letter: char| {
            letter.is_whitespace() || letter.is_control() || "<>\",;:".contains(letter)
        };
        if email.len() > 254 || email.split('@').count() != 2 || email.chars().any(breaks) {
            return Err(format!("{} is not an email address", self.email));
        }
        Ok(Person {
            email,
            name: Text::bounded(&self.name, 200),
            status: String::new(),
            matrix: Text::bounded(&self.matrix, 255),
        })
    }
}
