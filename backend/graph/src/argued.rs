//! What a document's arguments come to. The validation copies a variable at
//! every place that names it, before it looks at any type, so a long one
//! named a thousand times is a thousand long ones.

use std::collections::HashMap;
use std::convert::Infallible;

use async_graphql::parser::types::{Directive, ExecutableDocument, Field};
use async_graphql::{Name, Value, Variables};

/// What a value takes in memory beside its text, and how far down it is
/// followed: `serde_json` reads no deeper.
enum Each {
    Bytes = 32,
    Nested = 128,
}

/// Weighs arguments, in bytes.
pub(crate) struct Argued<'doc> {
    /// What each variable comes to, the longer of what was sent and the
    /// default.
    variables: HashMap<&'doc str, usize>,
}

impl<'doc> Argued<'doc> {
    pub(crate) fn with(document: &'doc ExecutableDocument, sent: &'doc Variables) -> Argued<'doc> {
        let sent = sent.iter().map(|(name, value)| (name.as_str(), value));
        let operations = document.operations.iter();
        let declared = operations.flat_map(|(_, operation)| &operation.node.variable_definitions);
        let defaults = declared.filter_map(|variable| {
            let default = variable.node.default_value.as_ref()?;
            Some((variable.node.name.node.as_str(), &default.node))
        });
        let mut variables = HashMap::new();
        for (name, value) in sent.chain(defaults) {
            let known = variables.entry(name).or_insert(0);
            *known = Argued::weight(value, 0).max(*known);
        }
        Argued { variables }
    }

    /// What `field` is given.
    pub(crate) fn field(&self, field: &Field) -> usize {
        field.arguments.iter().fold(0, |sum: usize, (_, value)| {
            let mut named = 0;
            let filled = |name| Ok::<_, Infallible>(self.filled(&name, &mut named));
            let Ok(written) = value.node.clone().into_const_with(filled);
            sum.saturating_add(Argued::weight(&written, 0))
                .saturating_add(named)
        })
    }

    /// What `directive` is given.
    pub(crate) fn directive(&self, directive: &Directive) -> usize {
        directive
            .arguments
            .iter()
            .fold(0, |sum: usize, (_, value)| {
                let mut named = 0;
                let filled = |name| Ok::<_, Infallible>(self.filled(&name, &mut named));
                let Ok(written) = value.node.clone().into_const_with(filled);
                sum.saturating_add(Argued::weight(&written, 0))
                    .saturating_add(named)
            })
    }

    /// Adds the variable `name` to `named`, and leaves nothing in its place.
    fn filled(&self, name: &Name, named: &mut usize) -> Value {
        let one = self.variables.get(name.as_str()).copied().unwrap_or(0);
        *named = named.saturating_add(one);
        Value::Null
    }

    fn weight(value: &Value, depth: usize) -> usize {
        if depth > Each::Nested as usize {
            return usize::MAX;
        }
        let inside = match value {
            Value::String(text) => text.len(),
            Value::Binary(bytes) => bytes.len(),
            Value::Enum(name) => name.len(),
            Value::List(items) => items.iter().fold(0, |sum: usize, item| {
                sum.saturating_add(Argued::weight(item, depth + 1))
            }),
            Value::Object(entries) => entries.iter().fold(0, |sum: usize, (name, item)| {
                let entry = Argued::weight(item, depth + 1);
                sum.saturating_add(name.len()).saturating_add(entry)
            }),
            _ => 0,
        };
        inside.saturating_add(Each::Bytes as usize)
    }
}
