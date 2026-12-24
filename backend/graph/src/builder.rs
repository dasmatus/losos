//! Reads the `.graphql` files into a schema that can run.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use async_graphql::dynamic::{self, InputObject, InputValue, Object, Scalar, SchemaBuilder};
use async_graphql::dynamic::{SchemaError, TypeRef};
use async_graphql::parser::types::{
    BaseType, FieldDefinition, InputValueDefinition, Type, TypeKind, TypeSystemDefinition,
};
use async_graphql::parser::{parse_schema, Error as ParseError};
use async_graphql::{Positioned, Value as GraphValue};

use crate::field::{Field, Holds};
use crate::Route;

/// Why the schema's text makes no schema.
#[derive(Debug, thiserror::Error)]
pub enum BadSchema {
    #[error("the schema does not parse: {0}")]
    Parse(#[from] ParseError),
    #[error("the schema does not hold together: {0}")]
    Build(#[from] SchemaError),
    #[error("{0} names no route its arguments fill: @route(is: \"GET /api/...\")")]
    NoRoute(String),
    #[error("{0} is a kind of type the schema does not use")]
    Kind(String),
    #[error("{0} is declared twice")]
    Twice(String),
}

/// What reading the files gathers.
#[derive(Default)]
pub(crate) struct Builder {
    pub(crate) routes: Vec<(String, Route)>,
    objects: BTreeSet<String>,
}

impl Builder {
    /// Reads every definition and registers it; the caller finishes.
    pub(crate) fn read(&mut self, text: &str) -> Result<SchemaBuilder, BadSchema> {
        let document = parse_schema(text)?;
        let types: Vec<_> = document
            .definitions
            .into_iter()
            .filter_map(|definition| match definition {
                TypeSystemDefinition::Type(declared) => Some(declared.node),
                _ => None,
            })
            .collect();
        for declared in &types {
            if matches!(declared.kind, TypeKind::Object(_)) {
                self.objects.insert(declared.name.node.to_string());
            }
        }
        // A service whose routes only read has no Mutation.
        let writes = types
            .iter()
            .any(|declared| declared.name.node == "Mutation");
        let mut seen = BTreeSet::new();
        let mut roots = BTreeMap::from([("Query", Vec::new()), ("Mutation", Vec::new())]);
        let mut schema = dynamic::Schema::build("Query", writes.then_some("Mutation"), None)
            .register(Scalar::new("JSON").description("Any JSON value."));
        for declared in types {
            let name = declared.name.node.to_string();
            let root = roots.get_mut(name.as_str());
            if root.is_none() && !seen.insert(name.clone()) {
                return Err(BadSchema::Twice(name));
            }
            match (declared.kind, root) {
                (TypeKind::Object(object), Some(fields)) => fields.extend(object.fields),
                (TypeKind::Object(object), None) => {
                    schema = schema.register(self.object(&name, &object.fields));
                }
                (TypeKind::InputObject(input), _) => {
                    schema = schema.register(Self::input(&name, &input.fields));
                }
                _ => return Err(BadSchema::Kind(name)),
            }
        }
        roots.retain(|name, _| writes || *name == "Query");
        for (name, fields) in roots {
            schema = schema.register(self.root(name, &fields)?);
        }
        Ok(schema)
    }

    /// `Query` or `Mutation`: a query's routes only read, a mutation's do not.
    fn root(
        &mut self,
        name: &str,
        fields: &[Positioned<FieldDefinition>],
    ) -> Result<Object, BadSchema> {
        let mut object = Object::new(name);
        for declared in fields.iter().map(|field| &field.node) {
            let spelled = format!("{name}.{}", declared.name.node);
            let route = Self::route(declared)
                .filter(|route| route.reads == (name == "Query"))
                .ok_or(BadSchema::NoRoute(spelled))?;
            let field_name = declared.name.node.to_string();
            self.routes.push((field_name.clone(), route.clone()));
            let ty = Self::type_ref(&declared.ty.node);
            let (field, route) = (
                Field::new(&field_name, self.holds(&ty), &ty),
                Arc::new(route),
            );
            let mut built = dynamic::Field::new(field_name, ty, move |context| {
                field.answered_by(&route, context)
            });
            if let Some(text) = &declared.description {
                built = built.description(text.node.clone());
            }
            for argument in &declared.arguments {
                built = built.argument(Self::input_value(&argument.node));
            }
            object = object.field(built);
        }
        Ok(object)
    }

    fn object(&self, name: &str, fields: &[Positioned<FieldDefinition>]) -> Object {
        fields
            .iter()
            .map(|field| &field.node)
            .fold(Object::new(name), |object, declared| {
                let ty = Self::type_ref(&declared.ty.node);
                let field = Field::new(&declared.name.node, self.holds(&ty), &ty);
                let built =
                    dynamic::Field::new(declared.name.node.to_string(), ty, move |context| {
                        field.inside(&context)
                    });
                object.field(match &declared.description {
                    Some(text) => built.description(text.node.clone()),
                    None => built,
                })
            })
    }

    fn input(name: &str, fields: &[Positioned<InputValueDefinition>]) -> InputObject {
        fields.iter().fold(InputObject::new(name), |input, field| {
            input.field(Self::input_value(&field.node))
        })
    }

    fn input_value(declared: &InputValueDefinition) -> InputValue {
        let ty = Self::type_ref(&declared.ty.node);
        let value = InputValue::new(declared.name.node.to_string(), ty);
        match &declared.description {
            Some(text) => value.description(text.node.clone()),
            None => value,
        }
    }

    fn route(declared: &FieldDefinition) -> Option<Route> {
        let directive = declared
            .directives
            .iter()
            .find(|directive| directive.node.name.node == "route")?;
        let argument = |name| Some(&directive.node.get_argument(name)?.node);
        let Some(GraphValue::String(spelled)) = argument("is") else {
            return None;
        };
        let mut route = Route::parse(spelled)?;
        route.reads |= matches!(argument("reads"), Some(GraphValue::Boolean(true)));
        let filled = route.params().all(|param| {
            let mut arguments = declared.arguments.iter();
            arguments.any(|argument| argument.node.name.node == param)
        });
        filled.then_some(route)
    }

    fn holds(&self, ty: &TypeRef) -> Holds {
        if self.objects.contains(ty.type_name()) {
            Holds::Object
        } else {
            Holds::Leaf
        }
    }

    fn type_ref(ty: &Type) -> TypeRef {
        let base = match &ty.base {
            BaseType::Named(name) => TypeRef::Named(name.to_string().into()),
            BaseType::List(item) => TypeRef::List(Box::new(Self::type_ref(item))),
        };
        if ty.nullable {
            base
        } else {
            TypeRef::NonNull(Box::new(base))
        }
    }
}
