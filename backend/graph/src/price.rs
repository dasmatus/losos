//! What an answer comes to, reckoned from what the route sent and what was
//! asked of it, before any of it is made. A short query inside a long list
//! is a large answer.

use async_graphql::SelectionField;
use serde_json::Value;

/// How much of a text counts as one value.
enum Text {
    Bytes = 64,
}

/// A field that was asked for, with the ones inside it.
pub(crate) struct Price<'name> {
    name: &'name str,
    inside: Vec<Price<'name>>,
}

impl<'name> Price<'name> {
    pub(crate) fn of(field: SelectionField<'name>) -> Price<'name> {
        Price {
            name: field.name(),
            inside: field.selection_set().map(Price::of).collect(),
        }
    }

    /// Takes `value`, asked for as this field, out of what is `left`.
    /// `None` once that is not enough, however much more there is.
    pub(crate) fn pay(&self, value: &Value, left: usize) -> Option<usize> {
        match value {
            Value::Array(items) => items
                .iter()
                .try_fold(left, |left, item| self.pay(item, left.checked_sub(1)?)),
            Value::Object(entries) if self.inside.is_empty() => entries
                .values()
                .try_fold(left, |left, item| self.pay(item, left.checked_sub(1)?)),
            Value::Object(entries) => self.inside.iter().try_fold(left, |left, field| {
                let left = left.checked_sub(1)?;
                match entries.get(field.name) {
                    Some(value) => field.pay(value, left),
                    None => Some(left),
                }
            }),
            Value::String(text) => left.checked_sub(Self::written(text) / Text::Bytes as usize),
            _ => Some(left),
        }
    }

    /// How long `text` is as JSON, which spells a control character out in
    /// six bytes: a log of them is six times as long.
    fn written(text: &str) -> usize {
        let each = text.bytes().map(|byte| match byte {
            byte if byte.is_ascii_control() => 6,
            b'"' | b'\\' => 2,
            _ => 1,
        });
        each.sum()
    }
}
