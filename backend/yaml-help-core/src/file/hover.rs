//! What the word under the pointer is.

use alloc::string::ToString;

use losos_editor_core::{Hover, Language};

use super::YamlFile;
use crate::{
    entry::{Entry, Step},
    expression::Expression,
    kind::Kind,
    schema::{Mark, Member},
    types::Type,
};

impl YamlFile {
    pub(super) fn word(&self, at: usize) -> Option<Hover> {
        let entry = self.names.holding(at)?;
        if entry.is_key() {
            let Some(Step::Key(name)) = entry.path().last() else {
                return None;
            };
            let types = self.types(entry.place()).into_iter();
            let mut members = types.filter_map(|one| match one {
                Type::Named(mapping) => self.schema.member(&mapping, name),
                _ => None,
            });
            let member = members
                .next()
                .filter(|member| !member.name().starts_with('*'))?;
            return Some(self.told(entry.range().clone(), &member));
        }
        self.expressed(entry, at).or_else(|| self.chosen(entry))
    }

    fn told(&self, range: core::ops::Range<usize>, member: &Member) -> Hover {
        let about = match (member.mark(), self.kind) {
            (Mark::Quiet, Kind::CloudInit) => None,
            (Mark::Quiet, _) => Some("yamlHelp.unused".to_string()),
            (Mark::Refused, _) => Some("yamlHelp.refused".to_string()),
            _ => Some(member.about().clone()),
        };
        let range = self.place().range(range.start, range.end);
        Hover::new(range, member.shape(), about)
    }

    /// A name in an expression.
    fn expressed(&self, entry: &Entry, at: usize) -> Option<Hover> {
        if self.kind != Kind::Workflow {
            return None;
        }
        let from = entry.range().start;
        let within = at - from;
        let parts = Expression::parts(entry).into_iter();
        let mut parts = parts.filter(|part| part.start <= within && within <= part.end);
        let part = parts.next_back()?;
        let written = &self.text[from + part.start..from + part.end];
        let split = within - part.start;
        let letter = |letter: char| letter.is_alphanumeric() || "_-".contains(letter);
        let start = written[..split].trim_end_matches(letter).len();
        let rest = &written[split..];
        let end = split + rest.len() - rest.trim_start_matches(letter).len();
        let expression = Expression::new(&self.schema, &self.names, entry.path());
        let member = expression.member(&written[..end])?;
        let base = from + part.start;
        Some(self.told(base + start..base + end, &member))
    }

    /// One of the words a value is chosen from.
    fn chosen(&self, entry: &Entry) -> Option<Hover> {
        let word = entry.text().split('@').next()?;
        let mut types = self.types(entry.path()).into_iter();
        types.find_map(|one| {
            let Type::Named(name) = one else { return None };
            let choices = self.schema.choices(&name)?.into_iter();
            let known = choices.map(|choice| choice.split('@').next() == Some(word));
            known.into_iter().any(|known| known).then(|| {
                let range = self.place().range(entry.range().start, entry.range().end);
                Hover::new(
                    range,
                    entry.text().clone(),
                    Some(self.schema.about(&name, word)),
                )
            })
        })
    }
}
