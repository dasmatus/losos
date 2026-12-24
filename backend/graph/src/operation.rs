//! The whole operation of each root field, for a client that knows no
//! schema: the document that asks for everything the field answers, and
//! its arguments as a JSON schema.

use std::collections::BTreeMap;

use async_graphql::parser::parse_schema;
use async_graphql::parser::types::{
    BaseType, FieldDefinition, ObjectType, Type, TypeKind, TypeSystemDefinition,
};
use async_graphql::Positioned;
use serde_json::{json, Map, Value};

use crate::BadSchema;

/// One root field, ready to be asked.
#[derive(Debug, Clone, PartialEq)]
pub struct Operation {
    /// Whether it is a field of `Query`.
    pub reads: bool,
    /// The document; its variables are the field's arguments by name.
    pub document: String,
    /// The JSON schema of the variables.
    pub arguments: Value,
}

/// Every root field's [`Operation`], by the field's name.
#[derive(Debug, Clone, Default)]
pub struct Operations {
    types: BTreeMap<String, TypeKind>,
    fields: BTreeMap<String, Operation>,
}

/// How far a document follows the types.
enum Reach {
    /// How often a type is asked for inside itself.
    Itself = 4,
}

impl Operations {
    /// Reads the schema's text.
    /// # Errors
    /// When it does not parse.
    pub fn parse(text: &str) -> Result<Operations, BadSchema> {
        let mut operations = Operations::default();
        let mut roots = Vec::new();
        for definition in parse_schema(text)?.definitions {
            let TypeSystemDefinition::Type(declared) = definition else {
                continue;
            };
            let name = declared.node.name.node.to_string();
            match (name.as_str(), declared.node.kind) {
                ("Query", TypeKind::Object(root)) => roots.push((true, root)),
                ("Mutation", TypeKind::Object(root)) => roots.push((false, root)),
                (_, kind) => drop(operations.types.insert(name, kind)),
            }
        }
        for (reads, root) in roots {
            operations.read_root(reads, &root);
        }
        Ok(operations)
    }

    /// The operation of the root field called `field`.
    #[must_use]
    pub fn get(&self, field: &str) -> Option<&Operation> {
        self.fields.get(field)
    }

    /// Every field's name with its operation.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &Operation)> {
        self.fields
            .iter()
            .map(|(name, operation)| (name.as_str(), operation))
    }

    fn read_root(&mut self, reads: bool, root: &ObjectType) {
        for field in root.fields.iter().map(|field| &field.node) {
            let operation = Operation {
                reads,
                document: self.document(reads, field),
                arguments: self.arguments(field),
            };
            self.fields.insert(field.name.node.to_string(), operation);
        }
    }

    fn document(&self, reads: bool, field: &FieldDefinition) -> String {
        let kind = if reads { "query" } else { "mutation" };
        let name = &field.name.node;
        let arguments = field.arguments.iter().map(|argument| &argument.node);
        let declared: Vec<_> = arguments
            .clone()
            .map(|argument| format!("${}: {}", argument.name.node, argument.ty.node))
            .collect();
        let passed: Vec<_> = arguments
            .map(|argument| format!("{0}: ${0}", argument.name.node))
            .collect();
        let (declared, passed) = (Self::listed(&declared), Self::listed(&passed));
        let selection = self.selection(&field.ty.node, &mut Vec::new());
        let selection = selection.unwrap_or_default();
        format!("{kind}{declared} {{ {name}{passed}{selection} }}")
    }

    /// `(a, b)`, or nothing for none.
    fn listed(items: &[String]) -> String {
        if items.is_empty() {
            String::new()
        } else {
            format!("({})", items.join(", "))
        }
    }

    /// What to select of a type: nothing of a leaf, `None` for a type that
    /// has been inside itself often enough and is left out.
    fn selection(&self, ty: &Type, above: &mut Vec<String>) -> Option<String> {
        let name = Self::name(ty);
        let Some(TypeKind::Object(object)) = self.types.get(name) else {
            return Some(String::new());
        };
        if above.iter().filter(|seen| *seen == name).count() >= Reach::Itself as usize {
            return None;
        }
        above.push(name.to_string());
        let fields: Vec<_> = object
            .fields
            .iter()
            .filter_map(|field| {
                let inside = self.selection(&field.node.ty.node, above)?;
                Some(format!("{}{inside}", field.node.name.node))
            })
            .collect();
        above.pop();
        Some(format!(" {{ {} }}", fields.join(" ")))
    }

    fn name(ty: &Type) -> &str {
        match &ty.base {
            BaseType::Named(name) => name.as_str(),
            BaseType::List(item) => Self::name(item),
        }
    }

    fn arguments(&self, field: &FieldDefinition) -> Value {
        let arguments = field.arguments.iter().map(|argument| &argument.node);
        self.object(arguments.map(|argument| {
            (
                argument.name.node.as_str(),
                &argument.ty.node,
                &argument.description,
            )
        }))
    }

    fn object<'a>(
        &self,
        members: impl Iterator<Item = (&'a str, &'a Type, &'a Option<Positioned<String>>)>,
    ) -> Value {
        let (mut properties, mut required) = (Map::new(), Vec::new());
        for (name, ty, description) in members {
            let mut shape = self.shape(ty);
            if let Some(text) = description {
                shape["description"] = json!(text.node);
            }
            properties.insert(name.to_string(), shape);
            if !ty.nullable {
                required.push(name.to_string());
            }
        }
        json!({
            "type": "object",
            "properties": properties,
            "required": required,
            "additionalProperties": false,
        })
    }

    fn shape(&self, ty: &Type) -> Value {
        let name = match &ty.base {
            BaseType::List(item) => return json!({ "type": "array", "items": self.shape(item) }),
            BaseType::Named(name) => name.as_str(),
        };
        if let Some(TypeKind::InputObject(input)) = self.types.get(name) {
            let members = input.fields.iter().map(|field| &field.node);
            return self.object(
                members.map(|field| (field.name.node.as_str(), &field.ty.node, &field.description)),
            );
        }
        match name {
            "String" | "ID" => json!({ "type": "string" }),
            "Int" => json!({ "type": "integer" }),
            "Float" => json!({ "type": "number" }),
            "Boolean" => json!({ "type": "boolean" }),
            _ => json!({}),
        }
    }
}

#[cfg(test)]
mod tests;
