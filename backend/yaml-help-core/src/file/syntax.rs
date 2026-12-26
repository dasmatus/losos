//! What YAML itself refuses, found by the parser the box reads files with.

use alloc::{format, string::ToString};

use losos_editor_core::{Flaw, Place};
use serde_yaml::{Deserializer, Error, Value};

#[derive(losos_fields::Fields)]
#[fields(new)]
pub(super) struct Syntax<'a> {
    text: &'a str,
}

impl Syntax<'_> {
    /// The first mistake, on the word or line it is found at.
    pub(super) fn flaw(&self) -> Option<Flaw> {
        let mut documents = Deserializer::from_str(self.text);
        let broken = documents
            .find_map(|document| <Value as serde::Deserialize>::deserialize(document).err())?;
        Some(self.flawed(&broken))
    }

    fn flawed(&self, broken: &Error) -> Flaw {
        let place = Place::new(self.text);
        let written = broken.to_string();
        let Some(found) = broken.location() else {
            return Flaw::error(place.range(0, self.text.len()), &written);
        };
        let where_it_is = format!(" at line {} column {}", found.line(), found.column());
        let says = written.replace(&where_it_is, "");
        // At the end of the text there is nothing left to mark.
        let written = self.text.trim_end();
        let from = place
            .letter(found.line(), found.column())
            .min(written.len());
        let rest = written[from..].split('\n').next().unwrap_or_default();
        if !rest.trim().is_empty() {
            return Flaw::error(place.range(from, from + rest.trim_end().len()), &says);
        }
        let line = written[..from].rfind('\n').map_or(0, |end| end + 1);
        let indent = written[line..from].len() - written[line..from].trim_start().len();
        Flaw::error(place.range(line + indent, from), &says)
    }
}
