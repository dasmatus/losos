//! Edits of a command and of a healthcheck.

use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use serde_json::{json, Value};

use super::change::Target;
use super::edits::{Draw, Edits};
use super::setting::Words;
use super::{Change, Refused, Step};

impl Edits<'_> {
    pub(crate) fn words(
        &mut self,
        name: &str,
        service: &Value,
        change: &Change,
        draw: Draw<'_>,
    ) -> Result<(), Refused> {
        let is_health = change.set() == Target::Healthcheck;
        let (way, old) = if is_health {
            (
                vec!["healthcheck", "test"],
                service.pointer("/healthcheck/test"),
            )
        } else {
            (vec!["command"], service.get("command"))
        };
        let old = match old.filter(|old| !old.is_null()) {
            Some(old) => Words::of(old).ok_or(Refused::Reach)?,
            None => Vec::new(),
        };
        let asked = change.to().as_array().and_then(|_| Words::of(change.to()));
        let asked = asked
            .filter(|words| !words.is_empty())
            .ok_or(Refused::Shape)?;
        let words = asked
            .iter()
            .map(|word| self.veil().lift(word, &mut *draw))
            .collect::<Result<Vec<String>, Refused>>()?;
        self.guard().words(&old, &asked, &words)?;
        if is_health && !Self::is_real_test(&words) {
            return Err(Refused::FakeHealth);
        }
        let way = way
            .into_iter()
            .map(|key| Step::Key(key.to_owned()))
            .collect();
        self.put(name, way, Some(json!(words)));
        Ok(())
    }
}
