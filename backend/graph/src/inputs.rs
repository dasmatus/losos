//! The input types of a schema, and a value made into one of them the way
//! the GraphQL specification says: async-graphql's dynamic schema checks a
//! value only while each of its variables is given, and makes no list.

use std::collections::BTreeMap;

use async_graphql::dynamic::{InputObject, InputValue, TypeRef};
use async_graphql::indexmap::IndexMap;
use async_graphql::parser::types::{BaseType, InputValueDefinition, Type};
use async_graphql::{Error, Name, Positioned, Value as GraphValue};

use crate::Route;

/// What each field of an input, or each argument of a field, takes.
pub(crate) type Fields = BTreeMap<String, TypeRef>;

/// Every input type by its name.
#[derive(Debug, Default)]
pub(crate) struct Inputs(BTreeMap<String, Fields>);

impl Inputs {
    /// Notes an input type down and returns it for the schema.
    pub(crate) fn declare(
        &mut self,
        name: &str,
        fields: &[Positioned<InputValueDefinition>],
    ) -> InputObject {
        self.0.insert(name.to_string(), Self::fields(fields));
        fields.iter().fold(InputObject::new(name), |input, field| {
            input.field(Self::value(&field.node))
        })
    }

    pub(crate) fn fields(declared: &[Positioned<InputValueDefinition>]) -> Fields {
        let each = declared.iter().map(|value| &value.node);
        each.map(|value| (value.name.node.to_string(), Self::type_ref(&value.ty.node)))
            .collect()
    }

    pub(crate) fn value(declared: &InputValueDefinition) -> InputValue {
        let ty = Self::type_ref(&declared.ty.node);
        let value = InputValue::new(declared.name.node.to_string(), ty);
        match &declared.description {
            Some(text) => value.description(text.node.clone()),
            None => value,
        }
    }

    pub(crate) fn type_ref(ty: &Type) -> TypeRef {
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

    /// Whether these arguments fill the route's path, and each one that goes
    /// into the URL is a single word there: no list and no input type.
    pub(crate) fn fill(&self, route: &Route, taken: &Fields) -> bool {
        let named = route.params().all(|param| taken.contains_key(param));
        named
            && taken.iter().all(|(name, ty)| {
                let word = match ty {
                    TypeRef::NonNull(inner) => inner,
                    other => other,
                };
                let single = matches!(word, TypeRef::Named(kind) if !self.0.contains_key(&**kind));
                single || route.carries(name)
            })
    }

    /// `value` as the type at `place` takes it: one value where a list
    /// belongs is a list of it, and an input holds only what it declares.
    pub(crate) fn fit(
        &self,
        place: &str,
        ty: &TypeRef,
        value: GraphValue,
    ) -> Result<GraphValue, Error> {
        match (ty, value) {
            (TypeRef::NonNull(_), GraphValue::Null) => {
                Err(Error::new(format!("{place} needs a value")))
            }
            (TypeRef::NonNull(inner), value) => self.fit(place, inner, value),
            (_, GraphValue::Null) => Ok(GraphValue::Null),
            (TypeRef::List(item), GraphValue::List(values)) => {
                let each = values.into_iter().enumerate();
                each.map(|(index, value)| self.fit(&format!("{place}.{index}"), item, value))
                    .collect::<Result<_, _>>()
                    .map(GraphValue::List)
            }
            (TypeRef::List(item), value) => {
                Ok(GraphValue::List(vec![self.fit(place, item, value)?]))
            }
            (TypeRef::Named(kind), value) => match (self.0.get(&**kind), value) {
                (Some(fields), GraphValue::Object(held)) => self.object(place, fields, held),
                (None, value) if Self::holds(kind, &value) => Ok(value),
                _ => Err(Error::new(format!("{place} is not a {kind}"))),
            },
        }
    }

    fn object(
        &self,
        place: &str,
        fields: &Fields,
        held: IndexMap<Name, GraphValue>,
    ) -> Result<GraphValue, Error> {
        let missing = fields.iter().find(|(name, ty)| {
            matches!(ty, TypeRef::NonNull(_)) && !held.contains_key(name.as_str())
        });
        if let Some((name, _)) = missing {
            return Err(Error::new(format!("{place}.{name} needs a value")));
        }
        let each = held.into_iter().map(|(name, value)| {
            let spelled = format!("{place}.{name}");
            let Some(ty) = fields.get(name.as_str()) else {
                return Err(Error::new(format!("there is no {spelled}")));
            };
            Ok((name, self.fit(&spelled, ty, value)?))
        });
        each.collect::<Result<_, _>>().map(GraphValue::Object)
    }

    /// Whether a scalar takes this value; `JSON` takes any.
    fn holds(kind: &str, value: &GraphValue) -> bool {
        match (kind, value) {
            ("Int" | "ID", GraphValue::Number(number)) => number.is_i64(),
            ("Float", value) => matches!(value, GraphValue::Number(_)),
            ("Boolean", value) => matches!(value, GraphValue::Boolean(_)),
            ("String" | "ID", value) => matches!(value, GraphValue::String(_)),
            (other, _) => other != "Int",
        }
    }
}
