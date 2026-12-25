//! How a field gets its value: a root field from its route, any other from
//! the JSON its parent holds.

use std::sync::Arc;

use async_graphql::dynamic::{FieldFuture, FieldValue, ResolverContext, TypeRef};
use async_graphql::{Error, ErrorExtensions, Value as GraphValue};
use serde_json::Value;

use crate::fit::Fit;
use crate::place::Place;
use crate::schema::Trip;

/// Which kind of value a field's type holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Holds {
    /// Another object, whose fields are read from its JSON.
    Object,
    /// A number, string, boolean or any JSON, passed on as it is.
    Leaf,
}

/// A field, ready to be resolved.
#[derive(Debug, Clone)]
pub(crate) struct Field {
    pub(crate) name: Arc<str>,
    pub(crate) holds: Holds,
    pub(crate) required: bool,
}

impl Field {
    pub(crate) fn new(name: &str, holds: Holds, ty: &TypeRef) -> Field {
        Field {
            name: name.into(),
            holds,
            required: matches!(ty, TypeRef::NonNull(_)),
        }
    }

    /// The field of an object: what its parent's JSON has under its name.
    pub(crate) fn inside<'ctx>(&self, context: &ResolverContext<'ctx>) -> FieldFuture<'ctx> {
        let found = context
            .parent_value
            .try_downcast_ref::<Value>()
            .and_then(|parent| {
                let value = parent.get(&*self.name).unwrap_or(&Value::Null);
                self.checked(value)?;
                Ok(self.borrowed(value))
            })
            .map_err(|error| Place::of(context.ctx).mark(error));
        FieldFuture::new(async move { found })
    }

    /// A root field: the answer of its route.
    pub(crate) fn answered_by<'ctx>(
        &self,
        fit: &Arc<Fit>,
        context: ResolverContext<'ctx>,
    ) -> FieldFuture<'ctx> {
        let (field, fit) = (self.clone(), fit.clone());
        FieldFuture::new(async move {
            let found = field.fetched(&fit, &context).await;
            found.map_err(|error| Place::of(context.ctx).mark(error))
        })
    }

    /// Calls the route with the field's arguments and checks its answer.
    async fn fetched<'ctx>(
        &self,
        fit: &Fit,
        context: &ResolverContext<'ctx>,
    ) -> Result<Option<FieldValue<'ctx>>, Error> {
        let call = fit.call(context.ctx).map_err(Self::misasked)?;
        let trip = context.data::<Trip>()?;
        let answer = trip
            .take(context.ctx.item.node.response_key().node.as_str(), call)
            .await
            .ok_or_else(|| Self::misasked(Error::new("too many fields in one request")))?;
        let body = answer.into_body()?;
        self.checked(&body)?;
        trip.budget.pay(&body, context.ctx.field())?;
        Ok(self.owned(body))
    }

    /// `error` as the caller's own, since no route was there to say so.
    fn misasked(error: Error) -> Error {
        error.extend_with(|_, extensions| extensions.set("status", 400))
    }

    /// Refuses a missing value the schema promises, by the field's name.
    fn checked(&self, value: &Value) -> Result<(), Error> {
        if self.required && value.is_null() {
            return Err(Error::new(format!("the answer has no {}", self.name)));
        }
        Ok(())
    }

    fn borrowed<'ctx>(&self, value: &'ctx Value) -> Option<FieldValue<'ctx>> {
        match (self.holds, value) {
            (_, Value::Null) => None,
            (Holds::Object, Value::Array(items)) => {
                let each = items.iter().map(|item| self.borrowed(item));
                Some(FieldValue::list(
                    each.map(|item| item.unwrap_or(FieldValue::NULL)),
                ))
            }
            (Holds::Object, object) => Some(FieldValue::borrowed_any(object)),
            (Holds::Leaf, leaf) => Self::leaf(leaf.clone()),
        }
    }

    fn owned(&self, value: Value) -> Option<FieldValue<'static>> {
        match (self.holds, value) {
            (_, Value::Null) => None,
            (Holds::Object, Value::Array(items)) => {
                let each = items.into_iter().map(|item| self.owned(item));
                Some(FieldValue::list(
                    each.map(|item| item.unwrap_or(FieldValue::NULL)),
                ))
            }
            (Holds::Object, object) => Some(FieldValue::owned_any(object)),
            (Holds::Leaf, leaf) => Self::leaf(leaf),
        }
    }

    fn leaf(value: Value) -> Option<FieldValue<'static>> {
        GraphValue::from_json(value).ok().map(FieldValue::value)
    }
}
