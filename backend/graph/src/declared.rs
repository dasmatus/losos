//! Refuses what the schema's text says and the schema would not hold: a name
//! declared twice, a default value, an argument of a field with no route.

use std::collections::BTreeSet;

use async_graphql::parser::types::{FieldDefinition, InputValueDefinition};
use async_graphql::Positioned;

use crate::BadSchema;

/// Checks one declaration's fields.
pub(crate) struct Declared;

impl Declared {
    /// The fields of an object. Only a root field takes arguments: nothing
    /// carries those of any other.
    pub(crate) fn fields(
        owner: &str,
        fields: &[Positioned<FieldDefinition>],
        root: bool,
    ) -> Result<(), BadSchema> {
        let mut seen = BTreeSet::new();
        for field in fields.iter().map(|field| &field.node) {
            let spelled = format!("{owner}.{}", field.name.node);
            if !root && !field.arguments.is_empty() {
                return Err(BadSchema::Dropped(spelled));
            }
            Self::values(&spelled, &field.arguments)?;
            if !seen.insert(&field.name.node) {
                return Err(BadSchema::Twice(spelled));
            }
        }
        Ok(())
    }

    /// The fields of an input, or the arguments of a root field.
    pub(crate) fn values(
        owner: &str,
        values: &[Positioned<InputValueDefinition>],
    ) -> Result<(), BadSchema> {
        let mut seen = BTreeSet::new();
        for value in values.iter().map(|value| &value.node) {
            let spelled = format!("{owner}.{}", value.name.node);
            if value.default_value.is_some() {
                return Err(BadSchema::Dropped(spelled));
            }
            if !seen.insert(&value.name.node) {
                return Err(BadSchema::Twice(spelled));
            }
        }
        Ok(())
    }
}
