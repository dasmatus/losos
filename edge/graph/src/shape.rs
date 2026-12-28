//! What each type holds, read from the schema's text, so that a request can
//! select all of it and an answer can be put back as the route wrote it.

use std::collections::BTreeMap;
use std::sync::Arc;

use async_graphql::parser::parse_schema;
use async_graphql::parser::types::{
    BaseType, FieldDefinition, Type, TypeKind, TypeSystemDefinition,
};
use losos_graph::BadSchema;
use serde_json::Value;

/// One field: its type's name, and what its answer needs.
#[derive(Debug, Clone)]
pub(crate) struct Shape {
    name: String,
    /// The type of its value, or of a list's items.
    holds: String,
    /// The type of its `input`, as the schema spells it.
    input: Option<String>,
    /// `@omitted`: the route leaves the key out where GraphQL says null.
    omitted: bool,
}

/// Every object type's fields, `Query`'s and `Mutation`'s included.
#[derive(Debug, Clone)]
pub(crate) struct Shapes {
    types: Arc<BTreeMap<String, Vec<Shape>>>,
}

impl Shapes {
    pub(crate) fn read(text: &str) -> Result<Shapes, BadSchema> {
        let mut types: BTreeMap<String, Vec<Shape>> = BTreeMap::new();
        for definition in parse_schema(text)?.definitions {
            let TypeSystemDefinition::Type(declared) = definition else {
                continue;
            };
            if let TypeKind::Object(object) = &declared.node.kind {
                let fields = object.fields.iter().map(|field| Shape::of(&field.node));
                let name = declared.node.name.node.to_string();
                types.entry(name).or_default().extend(fields);
            }
        }
        Ok(Shapes {
            types: Arc::new(types),
        })
    }

    /// The root field called `name`, with the root it is on.
    pub(crate) fn root(&self, name: &str) -> Option<(&'static str, &Shape)> {
        ["Query", "Mutation"].into_iter().find_map(|root| {
            let field = self
                .types
                .get(root)?
                .iter()
                .find(|field| field.name == name)?;
            Some((root, field))
        })
    }

    /// `{ every field of the type }`, or nothing for a scalar.
    pub(crate) fn selection(&self, holds: &str) -> String {
        let Some(fields) = self.types.get(holds) else {
            return String::new();
        };
        let each: Vec<String> = fields
            .iter()
            .map(|field| format!("{}{}", field.name, self.selection(&field.holds)))
            .collect();
        format!(" {{ {} }}", each.join(" "))
    }

    /// `value` without the nulls that stand for a key the route left out.
    pub(crate) fn restore(&self, holds: &str, value: Value) -> Value {
        match (self.types.get(holds), value) {
            (Some(_), Value::Array(items)) => items
                .into_iter()
                .map(|item| self.restore(holds, item))
                .collect(),
            (Some(fields), Value::Object(mut found)) => {
                for field in fields {
                    match found.get_mut(&field.name).map(Value::take) {
                        Some(Value::Null) if field.omitted => {
                            found.shift_remove(&field.name);
                        }
                        Some(inner) => {
                            found[&field.name] = self.restore(&field.holds, inner);
                        }
                        None => {}
                    }
                }
                Value::Object(found)
            }
            (_, value) => value,
        }
    }
}

impl Shape {
    pub(crate) fn holds(&self) -> &str {
        &self.holds
    }

    pub(crate) fn input(&self) -> Option<&str> {
        self.input.as_deref()
    }

    fn of(field: &FieldDefinition) -> Shape {
        let input = field
            .arguments
            .iter()
            .find(|argument| argument.node.name.node == "input");
        Shape {
            name: field.name.node.to_string(),
            holds: Shape::named(&field.ty.node),
            input: input.map(|argument| argument.node.ty.node.to_string()),
            omitted: field
                .directives
                .iter()
                .any(|directive| directive.node.name.node == "omitted"),
        }
    }

    /// The name of the type, out of its lists.
    fn named(ty: &Type) -> String {
        match &ty.base {
            BaseType::Named(name) => name.to_string(),
            BaseType::List(item) => Shape::named(item),
        }
    }
}
