//! From a field's arguments, as the request wrote them, to its route's call.

use std::sync::Arc;

use async_graphql::{Context, Error, Name, Value as GraphValue};

use crate::inputs::{Fields, Inputs};
use crate::{Call, Route};

/// A root field's route and what its arguments take.
#[derive(Debug, losos_fields::Fields)]
#[fields(build)]
pub(crate) struct Fit {
    route: Route,
    taken: Fields,
    inputs: Arc<Inputs>,
}

impl Fit {
    /// The call the field being resolved in `context` makes.
    pub(crate) fn call(&self, context: &Context<'_>) -> Result<Call, Error> {
        let mut arguments = Vec::new();
        for (name, written) in &context.item.node.arguments {
            let filled = written.node.clone().into_const_with(|variable| {
                Ok::<_, Error>(Self::variable(context, &variable).unwrap_or_else(Self::absent))
            })?;
            let taken = self.taken.get(name.node.as_str());
            let (Some(value), Some(ty)) = (Self::given(filled), taken) else {
                continue;
            };
            let value = self.inputs.fit(&name.node, ty, value)?;
            arguments.push((name.node.clone(), value.into_json()?));
        }
        self.route
            .call(&arguments)
            .ok_or_else(|| Error::new("an argument does not fit in the route"))
    }

    /// Stands for a variable the request gives no value. Neither a document
    /// nor JSON has binary values, so nothing a caller sends is taken for it.
    fn absent() -> GraphValue {
        GraphValue::Binary(String::new().into())
    }

    /// The value without its absent variables. Such a one leaves its place
    /// out: a null would be a value the caller never sent.
    fn given(filled: GraphValue) -> Option<GraphValue> {
        Some(match filled {
            GraphValue::Binary(_) => return None,
            GraphValue::List(items) => {
                let each = items.into_iter().map(Self::given);
                GraphValue::List(each.map(Option::unwrap_or_default).collect())
            }
            GraphValue::Object(fields) => {
                let each = fields.into_iter();
                let given = each.filter_map(|(name, value)| Some((name, Self::given(value)?)));
                GraphValue::Object(given.collect())
            }
            other => other,
        })
    }

    fn variable(context: &Context<'_>, name: &Name) -> Option<GraphValue> {
        let asked = context.query_env;
        let mut declared = asked.operation.node.variable_definitions.iter();
        let default = declared
            .find(|definition| definition.node.name.node == *name)
            .and_then(|definition| Some(definition.node.default_value.as_ref()?.node.clone()));
        asked.variables.get(name).cloned().or(default)
    }
}
