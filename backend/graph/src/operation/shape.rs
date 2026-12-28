//! The shape of what an operation asks for.

use super::Operations;
use async_graphql::parser::types::BaseType;
use async_graphql::parser::types::Type;
use async_graphql::parser::types::TypeKind;
use serde_json::json;
use serde_json::Value;

impl Operations {
    pub(super) fn shape(&self, ty: &Type) -> Value {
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
